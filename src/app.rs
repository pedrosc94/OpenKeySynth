//! Root application entity: state, input handling, playback clock, persistence.

use crate::audio::AudioEngine;
use crate::game::{format_time_short, GameEvent, Judge, Phase, PlayMode, PlayerState, ResultSummary};
use crate::midi_import::load_song_from_path;
use crate::midi_input::{MidiManager, MidiMsg};
use crate::model::{is_black_key, note_name, Hand, HandFilter, Song, HIGHEST_PITCH, LOWEST_PITCH};
use crate::display::{self, DisplayInfo};
use crate::songs::builtin_songs;
use crate::perf::PerfMonitor;
use crate::storage::{self, normalize_key, Settings, SongProgress, WindowMode};
use crate::theme::Palette;
use gpui::{
    Context, FocusHandle, KeyDownEvent, KeyUpEvent, MouseDownEvent, MouseMoveEvent,
    PathPromptOptions, Pixels, Window,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Library,
    Player,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LibFilter {
    All,
    Favorites,
    Imported,
    Beginner,
    Easy,
    Intermediate,
    Advanced,
}

impl LibFilter {
    pub fn label(self) -> &'static str {
        match self {
            LibFilter::All => "All Songs",
            LibFilter::Favorites => "Favorites",
            LibFilter::Imported => "My Imports",
            LibFilter::Beginner => "Beginner",
            LibFilter::Easy => "Easy",
            LibFilter::Intermediate => "Intermediate",
            LibFilter::Advanced => "Advanced",
        }
    }

    pub fn matches(self, song: &Song, progress: Option<&SongProgress>) -> bool {
        match self {
            LibFilter::All => true,
            LibFilter::Favorites => progress.is_some_and(|p| p.favorite),
            LibFilter::Imported => !song.is_builtin(),
            LibFilter::Beginner => song.difficulty <= 1,
            LibFilter::Easy => song.difficulty == 2,
            LibFilter::Intermediate => song.difficulty == 3,
            LibFilter::Advanced => song.difficulty >= 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortMode {
    Default,
    Title,
    Difficulty,
    Length,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            SortMode::Default => "Featured",
            SortMode::Title => "A–Z",
            SortMode::Difficulty => "Difficulty",
            SortMode::Length => "Length",
        }
    }

    pub fn next(self) -> Self {
        match self {
            SortMode::Default => SortMode::Title,
            SortMode::Title => SortMode::Difficulty,
            SortMode::Difficulty => SortMode::Length,
            SortMode::Length => SortMode::Default,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    General,
    Display,
    Gameplay,
    Audio,
    Controls,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliderId {
    FallTime,
    Volume,
    Metronome,
}

pub struct SliderDrag {
    pub id: SliderId,
    pub start_x: Pixels,
    pub start_value: f32,
    pub width: f32,
}

pub struct Toast {
    pub message: String,
    pub born: Instant,
}

#[derive(Clone, Copy, Debug)]
pub struct KeyGeom {
    pub pitch: u8,
    pub black: bool,
    pub x_units: f32,
    pub width_units: f32,
}

/// Geometry for all 88 keys, in "white-key width" units (52 white keys total).
pub fn build_key_geoms() -> Vec<KeyGeom> {
    const BLACK_W: f32 = 0.62;
    let mut geoms = Vec::with_capacity(88);
    let mut white_idx = 0usize;
    for pitch in LOWEST_PITCH..=HIGHEST_PITCH {
        let black = is_black_key(pitch);
        if black {
            geoms.push(KeyGeom {
                pitch,
                black,
                x_units: white_idx as f32 - BLACK_W / 2.0,
                width_units: BLACK_W,
            });
        } else {
            geoms.push(KeyGeom {
                pitch,
                black,
                x_units: white_idx as f32,
                width_units: 1.0,
            });
            white_idx += 1;
        }
    }
    geoms
}


pub struct SynthApp {
    pub focus_handle: FocusHandle,
    pub palette: Palette,
    pub settings: Settings,
    pub progress: HashMap<String, SongProgress>,
    pub songs: Vec<Song>,
    pub keys: Vec<KeyGeom>,

    pub screen: Screen,
    pub lib_filter: LibFilter,
    pub sort_mode: SortMode,
    pub search_query: String,
    pub search_active: bool,
    pub show_settings: bool,
    pub settings_tab: SettingsTab,
    /// Index into `settings.keybinds` currently waiting for a key press in Settings.
    pub keybind_capture: Option<usize>,

    pub audio: AudioEngine,
    pub midi: MidiManager,
    pub midi_tx: Sender<MidiMsg>,
    pub midi_rx: Receiver<MidiMsg>,
    pub midi_sustain: bool,

    pub held_keys: HashMap<u8, u32>,
    pub key_flashes: HashMap<u8, Instant>,
    pub wrong_key_flashes: HashMap<u8, Instant>,
    pub auto_flashes: HashMap<u8, (Instant, Hand)>,
    pub active_key_pitches: HashMap<String, u8>,
    pub mouse_note: Option<u8>,

    pub player: Option<PlayerState>,
    pub phase: Phase,
    pub ready_mode: PlayMode,
    pub ready_hand: HandFilter,
    pub ready_speed: f32,
    pub metronome_on: bool,
    pub last_beat: i64,
    pub result: Option<ResultSummary>,

    pub last_tick: Instant,
    /// Timestamp of the most recent rendered frame (used to let display-synced
    /// frames drive gameplay instead of racing the background MIDI timer).
    pub last_render: Instant,
    pub ambient_epoch: Instant,
    pub display_info: DisplayInfo,
    /// Apply the saved window mode/resolution on the first rendered frame.
    pub pending_window_apply: bool,
    window_apply_gen: u64,
    /// A vsync callback is currently scheduled to count down capped frames.
    vsync_tick_scheduled: bool,
    pub perf: PerfMonitor,
    pub toast: Option<Toast>,
    pub slider_drag: Option<SliderDrag>,
    pub now: Instant,
    pub confirm_reset: bool,
}

impl SynthApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        // Clear any temporary fullscreen display mode left over from a crash.
        display::restore_temporary_mode();
        let mut settings = storage::load_settings();
        let metronome_default = settings.metronome_default;
        let progress = storage::load_progress();
        let palette = Palette::for_theme(&settings.theme);

        let mut songs = builtin_songs();
        let mut valid_paths: Vec<String> = Vec::new();
        for path in settings.imported_paths.clone() {
            if let Ok(song) = load_song_from_path(std::path::Path::new(&path)) {
                if !songs.iter().any(|s| s.id == song.id) {
                    songs.push(song);
                    valid_paths.push(path);
                }
            }
        }
        settings.imported_paths = valid_paths;

        let audio = AudioEngine::new(settings.volume);
        let (midi_tx, midi_rx) = channel();
        let mut midi = MidiManager::new();
        if settings.auto_connect_midi {
            let target = settings
                .midi_device
                .clone()
                .filter(|name| midi.ports().iter().any(|p| p == name))
                .or_else(|| midi.ports().first().cloned());
            if let Some(port) = target {
                if let Err(err) = midi.connect(&port, midi_tx.clone()) {
                    midi.error = Some(err);
                }
            }
        }

        window.focus(&focus_handle, cx);
        window.on_window_should_close(cx, |_window, _cx| {
            display::restore_temporary_mode();
            true
        });
        let display_info = display::query(window);
        let pending_window_apply =
            settings.window_mode != WindowMode::Windowed || settings.resolution_width > 0;
        let app = Self {
            focus_handle,
            palette,
            settings,
            progress,
            songs,
            keys: build_key_geoms(),
            screen: Screen::Library,
            lib_filter: LibFilter::All,
            sort_mode: SortMode::Default,
            search_query: String::new(),
            search_active: false,
            show_settings: false,
            settings_tab: SettingsTab::General,
            keybind_capture: None,
            audio,
            midi,
            midi_tx,
            midi_rx,
            midi_sustain: false,
            held_keys: HashMap::new(),
            key_flashes: HashMap::new(),
            wrong_key_flashes: HashMap::new(),
            auto_flashes: HashMap::new(),
            active_key_pitches: HashMap::new(),
            mouse_note: None,
            player: None,
            phase: Phase::Ready,
            ready_mode: PlayMode::Performance,
            ready_hand: HandFilter::Both,
            ready_speed: 1.0,
            metronome_on: metronome_default,
            last_beat: i64::MIN,
            result: None,
            last_tick: Instant::now(),
            last_render: Instant::now(),
            ambient_epoch: Instant::now(),
            display_info,
            pending_window_apply,
            window_apply_gen: 0,
            vsync_tick_scheduled: false,
            perf: PerfMonitor::new(),
            toast: None,
            slider_drag: None,
            now: Instant::now(),
            confirm_reset: false,
        };

        // Idle / MIDI polling / fallback clock. Active rendering is driven by
        // display frames (uncapped) or the vsync-skipping tick (FPS capped).
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                if this.update(cx, |this, cx| this.on_tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        app
    }

    // ------------------------------------------------------------------ toast / persistence

    pub fn push_toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.toast = Some(Toast {
            message: message.into(),
            born: Instant::now(),
        });
        cx.notify();
    }

    pub fn persist_settings(&mut self) {
        self.settings.clamp_all();
        self.palette = Palette::for_theme(&self.settings.theme);
        self.audio.set_volume(self.settings.volume);
        self.sync_player_playable();
        if let Err(err) = storage::save_settings(&self.settings) {
            self.toast = Some(Toast {
                message: format!("Could not save settings: {err}"),
                born: Instant::now(),
            });
        }
    }

    /// Push the current computer-keyboard playable range into the active player so
    /// out-of-range notes relative to the selected hand auto-play as well.
    pub fn sync_player_playable(&mut self) {
        let mask = self.settings.playable_mask();
        let Some(player) = self.player.as_mut() else {
            return;
        };
        let song = &self.songs[player.song_idx];
        player.set_playable(song, mask);
    }

    // ------------------------------------------------------------------ display / window

    pub fn set_window_mode(
        &mut self,
        mode: WindowMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.window_mode == mode {
            return;
        }
        self.settings.window_mode = mode;
        self.persist_settings();
        self.apply_window_settings(window, cx);
        cx.notify();
    }

    pub fn set_resolution(
        &mut self,
        width: u32,
        height: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.resolution_width == width && self.settings.resolution_height == height {
            return;
        }
        self.settings.resolution_width = width;
        self.settings.resolution_height = height;
        if width == 0
            || height == 0
            || !self
                .display_info
                .supports_refresh(width, height, self.settings.refresh_hz)
        {
            self.settings.refresh_hz = 0;
        }
        self.persist_settings();
        self.apply_window_settings(window, cx);
        cx.notify();
    }

    pub fn set_refresh_rate(
        &mut self,
        refresh_hz: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.refresh_hz == refresh_hz {
            return;
        }
        self.settings.refresh_hz = refresh_hz;
        self.persist_settings();
        self.apply_window_settings(window, cx);
        cx.notify();
    }

    pub fn set_fps_limit(&mut self, playing: bool, fps: u32, cx: &mut Context<Self>) {
        if playing {
            self.settings.playing_fps_limit = fps;
        } else {
            self.settings.menu_fps_limit = fps;
        }
        self.persist_settings();
        cx.notify();
    }

    /// Apply the saved window mode / resolution / refresh rate. Fullscreen
    /// toggles are asynchronous in GPUI, so the transitions are sequenced with
    /// short waits and a generation counter cancels superseded requests.
    pub fn apply_window_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_apply_gen = self.window_apply_gen.wrapping_add(1);
        let generation = self.window_apply_gen;
        self.pending_window_apply = false;
        let mode = self.settings.window_mode;
        let res_w = self.settings.resolution_width;
        let res_h = self.settings.resolution_height;
        let refresh = self.settings.refresh_hz;
        let want_temp_mode = mode == WindowMode::FullScreen && res_w > 0 && res_h > 0;

        cx.spawn_in(window, async move |this, cx| {
            macro_rules! current {
                () => {
                    this.update(cx, |app, _| app.window_apply_gen == generation)
                        .unwrap_or(false)
                };
            }

            let mut display_changed = false;

            if !want_temp_mode && display::restore_temporary_mode() {
                display_changed = true;
                cx.background_executor()
                    .timer(Duration::from_millis(180))
                    .await;
                if !current!() {
                    return;
                }
            }

            if want_temp_mode {
                let result = match cx.update(|window, _| {
                    display::apply_mode(window, res_w, res_h, refresh)
                }) {
                    Ok(result) => result,
                    Err(_) => return,
                };
                if !current!() {
                    return;
                }
                match result {
                    Ok(()) => {
                        display_changed = true;
                        cx.background_executor()
                            .timer(Duration::from_millis(180))
                            .await;
                        if !current!() {
                            return;
                        }
                    }
                    Err(err) => {
                        if display::restore_temporary_mode() {
                            display_changed = true;
                            cx.background_executor()
                                .timer(Duration::from_millis(180))
                                .await;
                            if !current!() {
                                return;
                            }
                        }
                        this.update(cx, |app, cx| app.push_toast(format!("Display: {err}"), cx))
                            .ok();
                    }
                }
            }

            let is_fs = cx
                .update(|window, _| window.is_fullscreen())
                .unwrap_or(false);

            if mode == WindowMode::Windowed {
                if is_fs {
                    cx.update(|window, _| window.toggle_fullscreen()).ok();
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    if !current!() {
                        return;
                    }
                }
                if res_w > 0 && res_h > 0 {
                    let _ = cx.update(|window, app| {
                        let scale = f64::from(window.scale_factor().max(0.5));
                        let mut w = (f64::from(res_w) / scale).max(1.0) as f32;
                        let mut h = (f64::from(res_h) / scale).max(1.0) as f32;
                        if let Some(display) = window.display(app) {
                            let visible = display.visible_bounds().size;
                            w = w.min((f32::from(visible.width) - 24.0).max(1.0));
                            h = h.min((f32::from(visible.height) - 24.0).max(1.0));
                        }
                        window.resize(gpui::size(gpui::px(w), gpui::px(h)));
                    });
                }
            } else if display_changed {
                // Refit the borderless fullscreen window to the new display mode.
                if is_fs {
                    cx.update(|window, _| window.toggle_fullscreen()).ok();
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    if !current!() {
                        return;
                    }
                }
                cx.update(|window, _| window.toggle_fullscreen()).ok();
            } else if !is_fs {
                cx.update(|window, _| window.toggle_fullscreen()).ok();
            }

            cx.background_executor()
                .timer(Duration::from_millis(70))
                .await;
            if !current!() {
                return;
            }
            let info = cx
                .update(|window, _| display::query(window))
                .ok();
            if let Some(info) = info {
                this.update(cx, |app, cx| {
                    app.display_info = info;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    // ------------------------------------------------------------------ MIDI / import

    /// Move the computer-keyboard playable range by `delta` semitones and persist.
    pub fn shift_key_range(&mut self, delta: i16, cx: &mut Context<Self>) {
        let moved = self.settings.shift_range(delta);
        self.finish_range_shift(moved, delta, cx);
    }

    /// Jump the playable range to the next placement matching the configured key
    /// pattern (same white/black key layout) and persist.
    pub fn shift_key_range_pattern(&mut self, direction: i16, cx: &mut Context<Self>) {
        let moved = self.settings.shift_range_pattern(direction);
        self.finish_range_shift(moved, direction, cx);
    }

    fn finish_range_shift(&mut self, moved: bool, direction: i16, cx: &mut Context<Self>) {
        if !moved {
            let end = self.settings.range_start as i16 + self.settings.keybinds.len() as i16 - 1;
            let msg = if direction > 0 {
                format!("Range is at the top ({})", note_name(end.clamp(21, 108) as u8))
            } else {
                format!("Range is at the bottom ({})", note_name(self.settings.range_start))
            };
            self.push_toast(msg, cx);
            return;
        }
        self.persist_settings();
        self.push_toast(
            format!(
                "Playable keys {} – {} ({} keys)",
                note_name(self.settings.range_start),
                note_name(self.settings.range_end()),
                self.settings.keybinds.len()
            ),
            cx,
        );
    }

    /// Resize the computer-keyboard working range (7–24 keys) and persist.
    pub fn set_key_count(&mut self, count: usize, cx: &mut Context<Self>) {
        let target = count.clamp(storage::MIN_KEYS, storage::MAX_KEYS);
        if self.settings.keybinds.len() == target {
            return;
        }
        self.settings.set_key_count(target);
        if self
            .keybind_capture
            .is_some_and(|idx| idx >= self.settings.keybinds.len())
        {
            self.keybind_capture = None;
        }
        self.persist_settings();
        self.push_toast(
            format!(
                "Working keys: {} – {} ({} keys)",
                note_name(self.settings.range_start),
                note_name(self.settings.range_end()),
                self.settings.keybinds.len()
            ),
            cx,
        );
    }

    pub fn begin_keybind_capture(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.settings.keybinds.len() {
            self.keybind_capture = Some(idx);
            cx.notify();
        }
    }

    pub fn reset_keymap(&mut self, cx: &mut Context<Self>) {
        self.settings.keybinds = storage::default_keybinds();
        self.settings.range_start = storage::DEFAULT_RANGE_START;
        self.keybind_capture = None;
        self.persist_settings();
        self.push_toast("Keybinds and range reset to defaults", cx);
    }

    /// Computer-keyboard pitch for a keystroke (uses the typed character when available,
    /// so layout-specific keys such as ç, º or ´ match regardless of the layout).
    pub fn pitch_for_keystroke(&self, keystroke: &gpui::Keystroke) -> Option<u8> {
        if let Some(ch) = keystroke.key_char.as_deref()
            && let Some(pitch) = self.settings.pitch_for_key(ch)
        {
            return Some(pitch);
        }
        self.settings.pitch_for_key(&keystroke.key)
    }

    fn handle_keybind_capture(
        &mut self,
        idx: usize,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.to_ascii_lowercase();
        if key == "escape" {
            self.keybind_capture = None;
            cx.notify();
            return;
        }
        if event.is_held {
            return;
        }
        if key == "backspace" || key == "delete" {
            self.settings.assign_keybind(idx, None);
            self.keybind_capture = None;
            self.persist_settings();
            cx.notify();
            return;
        }
        let mods = event.keystroke.modifiers;
        if mods.control || mods.alt {
            return;
        }
        let raw = event
            .keystroke
            .key_char
            .as_deref()
            .and_then(normalize_key)
            .or_else(|| normalize_key(&event.keystroke.key));
        let Some(raw) = raw else {
            return;
        };
        if !self.settings.assign_keybind(idx, Some(&raw)) {
            return;
        }
        let pitch = self.settings.range_start as i16 + idx as i16;
        let label = self.settings.keybinds[idx].clone();
        self.keybind_capture = None;
        self.persist_settings();
        if let Ok(pitch) = u8::try_from(pitch)
            && pitch <= HIGHEST_PITCH
        {
            self.push_toast(format!("Bound {} → {}", note_name(pitch), label), cx);
        } else {
            cx.notify();
        }
    }

    pub fn set_midi_device(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        self.settings.midi_device = name.clone();
        match name {
            Some(port) => match self.midi.connect(&port, self.midi_tx.clone()) {
                Ok(()) => self.push_toast(format!("Connected MIDI: {port}"), cx),
                Err(err) => {
                    self.midi.error = Some(err.clone());
                    self.push_toast(err, cx);
                }
            },
            None => {
                self.midi.disconnect();
                self.push_toast("MIDI input disconnected", cx);
            }
        }
        self.persist_settings();
        cx.notify();
    }

    pub fn refresh_midi_ports(&mut self, cx: &mut Context<Self>) {
        self.midi.refresh_ports();
        if let Some(err) = &self.midi.error {
            let err = err.clone();
            self.push_toast(err, cx);
        } else {
            self.push_toast(format!("Found {} MIDI input(s)", self.midi.ports().len()), cx);
        }
        cx.notify();
    }

    pub fn import_midi_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut imported = 0usize;
        let mut errors: Vec<String> = Vec::new();
        for path in paths {
            match load_song_from_path(&path) {
                Ok(song) => {
                    if let Some(existing) = self.songs.iter().position(|s| s.id == song.id) {
                        self.songs[existing] = song;
                        imported += 1;
                    } else {
                        self.songs.push(song);
                        imported += 1;
                    }
                    let path_str = path.to_string_lossy().into_owned();
                    if !self
                        .settings
                        .imported_paths
                        .iter()
                        .any(|p| std::path::Path::new(p) == std::path::Path::new(&path_str))
                    {
                        self.settings.imported_paths.push(path_str);
                    }
                }
                Err(err) => errors.push(err),
            }
        }
        if imported > 0 {
            self.persist_settings();
            self.push_toast(
                format!(
                    "Imported {} MIDI {}",
                    imported,
                    if imported == 1 { "file" } else { "files" }
                ),
                cx,
            );
            self.screen = Screen::Library;
        }
        if let Some(err) = errors.first() {
            let msg = if errors.len() == 1 {
                err.clone()
            } else {
                format!("{err} (+{} more errors)", errors.len() - 1)
            };
            self.push_toast(msg, cx);
        }
        cx.notify();
    }

    pub fn begin_import(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Import MIDI files (.mid, .midi)".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    this.import_midi_paths(paths, cx);
                });
            }
        })
        .detach();
    }

    pub fn toggle_favorite(&mut self, song_idx: usize, cx: &mut Context<Self>) {
        let Some(song) = self.songs.get(song_idx) else {
            return;
        };
        let id = song.id.clone();
        let entry = self.progress.entry(id).or_default();
        entry.favorite = !entry.favorite;
        let _ = storage::save_progress(&self.progress);
        cx.notify();
    }

    // ------------------------------------------------------------------ navigation

    pub fn open_song(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(song) = self.songs.get(idx) else {
            return;
        };
        let mut player = PlayerState::new(
            song,
            idx,
            self.ready_mode,
            self.ready_hand,
            self.ready_speed,
            2.4,
        );
        player.set_playable(song, self.settings.playable_mask());
        player.position = -self.settings.note_fall_secs * 0.55;
        self.player = Some(player);
        self.result = None;
        self.phase = Phase::Ready;
        self.screen = Screen::Player;
        self.search_active = false;
        self.metronome_on = self.settings.metronome_default;
        self.last_beat = i64::MIN;
        self.held_keys.clear();
        self.key_flashes.clear();
        self.wrong_key_flashes.clear();
        self.auto_flashes.clear();
        self.active_key_pitches.clear();
        self.audio.all_off();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn back_to_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::Library;
        self.player = None;
        self.result = None;
        self.phase = Phase::Ready;
        self.held_keys.clear();
        self.key_flashes.clear();
        self.wrong_key_flashes.clear();
        self.auto_flashes.clear();
        self.active_key_pitches.clear();
        self.mouse_note = None;
        self.audio.all_off();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn start_ready(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.player.as_ref().map(|p| p.song_idx) else {
            return;
        };
        let Some(song) = self.songs.get(idx) else {
            return;
        };
        let mode = self.ready_mode;
        let hand = self.ready_hand;
        let speed = self.ready_speed;
        let lead_in = if self.settings.countdown { 3.0 } else { 1.2 };
        let mask = self.settings.playable_mask();
        if let Some(player) = self.player.as_mut() {
            player.clear_loop();
            player.set_playable(song, mask);
            player.reconfigure(song, mode, hand, speed, lead_in);
        }
        self.phase = Phase::Playing;
        self.result = None;
        self.last_beat = i64::MIN;
        self.auto_flashes.clear();
        self.wrong_key_flashes.clear();
        self.active_key_pitches.clear();
        self.audio.all_off();
        cx.notify();
    }

    pub fn restart_song(&mut self, cx: &mut Context<Self>) {
        if self.phase == Phase::Ready {
            self.start_ready(cx);
            return;
        }
        let Some(idx) = self.player.as_ref().map(|p| p.song_idx) else {
            return;
        };
        let Some(song) = self.songs.get(idx) else {
            return;
        };
        let lead_in = if self.settings.countdown { 3.0 } else { 1.2 };
        let mask = self.settings.playable_mask();
        if let Some(player) = self.player.as_mut() {
            let mode = player.mode;
            let hand = player.hand;
            let speed = player.speed;
            player.set_playable(song, mask);
            player.reconfigure(song, mode, hand, speed, lead_in);
        }
        self.phase = Phase::Playing;
        self.result = None;
        self.last_beat = i64::MIN;
        self.auto_flashes.clear();
        self.wrong_key_flashes.clear();
        self.active_key_pitches.clear();
        self.audio.all_off();
        cx.notify();
    }

    pub fn pause(&mut self, cx: &mut Context<Self>) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.audio.all_off();
            cx.notify();
        }
    }

    pub fn resume(&mut self, cx: &mut Context<Self>) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            if let Some(player) = &self.player {
                let song = &self.songs[player.song_idx];
                self.last_beat = (player.position.max(0.0) / song.beat_len()).floor() as i64;
            }
            cx.notify();
        }
    }

    pub fn toggle_play_pause(&mut self, cx: &mut Context<Self>) {
        match self.phase {
            Phase::Ready => self.start_ready(cx),
            Phase::Playing => self.pause(cx),
            Phase::Paused => self.resume(cx),
            Phase::Finished => self.restart_song(cx),
        }
    }

    pub fn finish_song(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.player.as_ref().map(|p| p.song_idx) else {
            return;
        };
        let Some(song) = self.songs.get(idx) else {
            return;
        };
        let Some(player) = self.player.as_ref() else {
            return;
        };
        let mut summary = player.build_summary(song);
        let mode = player.mode;
        let song_id = song.id.clone();
        match mode {
            PlayMode::Performance => {
                let entry = self.progress.entry(song_id).or_default();
                summary.previous_best = entry.best_score;
                summary.new_best = summary.score > entry.best_score;
                summary.improved_stars = summary.stars > entry.stars;
                entry.best_score = entry.best_score.max(summary.score);
                entry.best_accuracy = entry.best_accuracy.max(summary.accuracy);
                entry.stars = entry.stars.max(summary.stars);
                entry.best_combo = entry.best_combo.max(summary.max_combo);
                entry.plays += 1;
                entry.completed = true;
                let _ = storage::save_progress(&self.progress);
            }
            PlayMode::Practice => {
                let entry = self.progress.entry(song_id).or_default();
                entry.plays += 1;
                entry.practice_passes += 1;
                entry.best_combo = entry.best_combo.max(summary.max_combo);
                entry.completed = true;
                let _ = storage::save_progress(&self.progress);
            }
            PlayMode::Watch => {}
        }
        self.result = Some(summary);
        self.phase = Phase::Finished;
        self.audio.all_off();
        cx.notify();
    }

    // ------------------------------------------------------------------ input

    pub fn press_pitch(&mut self, pitch: u8, velocity: u8, cx: &mut Context<Self>) {
        if !(LOWEST_PITCH..=HIGHEST_PITCH).contains(&pitch) {
            return;
        }
        let count = self.held_keys.entry(pitch).or_insert(0);
        if *count > 0 {
            *count += 1;
            return;
        }
        *count = 1;
        self.audio.note_on(pitch, velocity.clamp(1, 127));
        let now = Instant::now();
        self.key_flashes.insert(pitch, now);
        if self.screen == Screen::Player && self.phase == Phase::Playing {
            let Some(player) = self.player.as_mut() else {
                cx.notify();
                return;
            };
            let song = &self.songs[player.song_idx];
            if matches!(player.press(song, pitch, velocity), Some(Judge::Wrong)) {
                self.wrong_key_flashes.insert(pitch, now);
            }
        }
        cx.notify();
    }

    pub fn release_pitch(&mut self, pitch: u8, cx: &mut Context<Self>) {
        if let Some(count) = self.held_keys.get_mut(&pitch) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.held_keys.remove(&pitch);
                self.audio.note_off(pitch);
                cx.notify();
            }
        }
    }

    pub fn mouse_press_key(&mut self, pitch: u8, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        if let Some(old) = self.mouse_note.take() {
            self.release_pitch(old, cx);
        }
        self.mouse_note = Some(pitch);
        self.press_pitch(pitch, 96, cx);
    }

    pub fn mouse_release_key(&mut self, cx: &mut Context<Self>) {
        if let Some(pitch) = self.mouse_note.take() {
            self.release_pitch(pitch, cx);
        }
    }

    pub fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.to_ascii_lowercase();
        let mods = event.keystroke.modifiers;
        let held = event.is_held;

        // Settings modal captures key rebinding, Escape and ignores gameplay keys.
        if self.show_settings {
            if let Some(idx) = self.keybind_capture {
                self.handle_keybind_capture(idx, event, cx);
            } else if key == "escape" {
                self.show_settings = false;
                self.persist_settings();
                cx.notify();
            }
            return;
        }

        // Search field text entry.
        if self.search_active {
            if key == "escape" {
                self.search_active = false;
                self.search_query.clear();
            } else if key == "enter" {
                self.search_active = false;
            } else if key == "backspace" {
                self.search_query.pop();
            } else if !mods.control && !mods.alt && !held {
                let mut typed: Option<String> = None;
                if key == "space" {
                    typed = Some(" ".to_string());
                } else if let Some(ch) = &event.keystroke.key_char {
                    if ch.chars().count() == 1 && !ch.chars().all(|c| c.is_control()) {
                        typed = Some(ch.clone());
                    }
                } else if key.chars().count() == 1 {
                    typed = Some(key.clone());
                }
                if let Some(t) = typed
                    && self.search_query.chars().count() < 48
                {
                    self.search_query.push_str(&t);
                }
            }
            cx.notify();
            return;
        }

        if key == "escape" {
            if self.screen == Screen::Player {
                self.back_to_library(window, cx);
            } else if !self.search_query.is_empty() {
                self.search_query.clear();
                cx.notify();
            }
            return;
        }

        match self.screen {
            Screen::Library => {
                if key == "/" || (mods.control && key == "f") {
                    self.search_active = true;
                    cx.notify();
                } else if mods.control && key == "o" {
                    self.begin_import(cx);
                }
            }
            Screen::Player => {
                // Global player shortcuts (keys chosen not to clash with the piano map).
                match key.as_str() {
                    "space" if !held => {
                        self.toggle_play_pause(cx);
                        return;
                    }
                    "r" if mods.control && !held => {
                        self.restart_song(cx);
                        return;
                    }
                    "m" if mods.control && !held => {
                        self.metronome_on = !self.metronome_on;
                        let msg = if self.metronome_on {
                            "Metronome on"
                        } else {
                            "Metronome off"
                        };
                        self.push_toast(msg, cx);
                        return;
                    }
                    "l" if mods.control && !held => {
                        let mode = self
                            .player
                            .as_ref()
                            .map(|p| p.mode)
                            .unwrap_or(self.ready_mode);
                        if mode == PlayMode::Performance {
                            self.push_toast("Loops are available in Watch and Practice", cx);
                        } else if self.phase == Phase::Ready || self.phase == Phase::Finished {
                            self.push_toast(
                                "Start the song, then press Ctrl+1 and Ctrl+2 for the loop",
                                cx,
                            );
                        } else {
                            let toggled = self.player.as_mut().and_then(|p| p.toggle_loop());
                            match toggled {
                                Some(true) => self.push_toast("Loop enabled", cx),
                                Some(false) => self.push_toast("Loop disabled", cx),
                                None => self.push_toast(
                                    "Set loop start with Ctrl+1 and loop end with Ctrl+2 first",
                                    cx,
                                ),
                            }
                        }
                        return;
                    }
                    "1" if mods.control && !held => {
                        if self.phase == Phase::Ready || self.phase == Phase::Finished {
                            return;
                        }
                        if let Some(player) = self.player.as_mut() {
                            if player.mode == PlayMode::Performance {
                                self.push_toast("Loops are available in Watch and Practice", cx);
                            } else {
                                let song = &self.songs[player.song_idx];
                                let msg = player.set_loop_a(song);
                                self.push_toast(msg, cx);
                            }
                        }
                        return;
                    }
                    "2" if mods.control && !held => {
                        if self.phase == Phase::Ready || self.phase == Phase::Finished {
                            return;
                        }
                        if let Some(player) = self.player.as_mut() {
                            if player.mode == PlayMode::Performance {
                                self.push_toast("Loops are available in Watch and Practice", cx);
                            } else {
                                let song = &self.songs[player.song_idx];
                                let msg = player.set_loop_b(song);
                                self.push_toast(msg, cx);
                            }
                        }
                        return;
                    }
                    "left" | "right" if mods.control && !held => {
                        let direction = if key == "left" { -1 } else { 1 };
                        if mods.shift {
                            self.shift_key_range_pattern(direction, cx);
                        } else {
                            self.shift_key_range(direction, cx);
                        }
                        return;
                    }
                    "left" | "right" if !held => {
                        let delta = if key == "left" { -5.0 } else { 5.0 };
                        self.seek_watch(delta, cx);
                        return;
                    }
                    "up" | "down" if !held => {
                        let delta = if key == "up" { 0.05 } else { -0.05 };
                        self.adjust_speed(delta, cx);
                        return;
                    }
                    "enter" | "tab" if !held => {
                        if let Some(player) = self.player.as_mut() {
                            if player.mode == PlayMode::Practice && player.practice_blocked {
                                let song = &self.songs[player.song_idx];
                                if player.skip_practice(song) {
                                    self.push_toast("Skipped note", cx);
                                }
                            }
                        }
                        return;
                    }
                    "h" if mods.control && !held && self.phase == Phase::Ready => {
                        self.ready_hand = self.ready_hand.next();
                        self.refresh_preview(cx);
                        return;
                    }
                    "e" if mods.control && !held && self.phase == Phase::Ready => {
                        self.ready_mode = match self.ready_mode {
                            PlayMode::Watch => PlayMode::Practice,
                            PlayMode::Practice => PlayMode::Performance,
                            PlayMode::Performance => PlayMode::Watch,
                        };
                        self.refresh_preview(cx);
                        return;
                    }
                    _ => {}
                }

                // Computer keyboard as a piano (uses the configured keybind map).
                if self.settings.keyboard_input && !mods.control && !mods.alt && !held {
                    if let Some(pitch) = self.pitch_for_keystroke(&event.keystroke) {
                        let id = normalize_key(&event.keystroke.key)
                            .or_else(|| {
                                event
                                    .keystroke
                                    .key_char
                                    .as_deref()
                                    .and_then(normalize_key)
                            })
                            .unwrap_or_else(|| event.keystroke.key.clone());
                        self.active_key_pitches.insert(id, pitch);
                        self.press_pitch(pitch, 100, cx);
                    }
                }
            }
        }
    }

    pub fn on_key_up(&mut self, event: &KeyUpEvent, cx: &mut Context<Self>) {
        if self.show_settings || self.search_active || self.screen != Screen::Player {
            return;
        }
        if !self.settings.keyboard_input {
            return;
        }
        let ks = &event.keystroke;
        let ids = [
            normalize_key(&ks.key),
            ks.key_char.as_deref().and_then(normalize_key),
        ];
        let mut released = None;
        for id in ids.into_iter().flatten() {
            if let Some(pitch) = self.active_key_pitches.remove(&id) {
                released = Some(pitch);
                break;
            }
        }
        if released.is_none()
            && let Some(pitch) = self.pitch_for_keystroke(ks)
        {
            // Shift may have been released first, changing the keystroke key name.
            let found = self
                .active_key_pitches
                .iter()
                .find(|(_, mapped)| **mapped == pitch)
                .map(|(id, _)| id.clone());
            if let Some(id) = found {
                self.active_key_pitches.remove(&id);
                released = Some(pitch);
            }
        }
        if let Some(pitch) = released {
            self.release_pitch(pitch, cx);
        }
    }

    /// Rebuild the ready-preview player when options change in the Ready phase.
    pub fn refresh_preview(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.player.as_ref().map(|p| p.song_idx) else {
            return;
        };
        let Some(song) = self.songs.get(idx) else {
            return;
        };
        let mut p = PlayerState::new(
            song,
            idx,
            self.ready_mode,
            self.ready_hand,
            self.ready_speed,
            2.4,
        );
        p.set_playable(song, self.settings.playable_mask());
        p.position = -self.settings.note_fall_secs * 0.55;
        self.player = Some(p);
        cx.notify();
    }

    pub fn seek_watch(&mut self, delta: f32, cx: &mut Context<Self>) {
        let Some(player) = self.player.as_mut() else {
            return;
        };
        if player.mode != PlayMode::Watch || self.phase == Phase::Finished {
            return;
        }
        let target = player.position + delta;
        let song = &self.songs[player.song_idx];
        player.seek_watch(song, target);
        self.audio.all_off();
        self.last_beat = i64::MIN;
        let pos = player.position;
        self.push_toast(format!("Jumped to {}", format_time_short(pos.max(0.0))), cx);
    }

    pub fn adjust_speed(&mut self, delta: f32, cx: &mut Context<Self>) {
        if self.phase == Phase::Ready {
            self.ready_speed = (self.ready_speed + delta).clamp(0.25, 2.0);
            self.refresh_preview(cx);
        } else if let Some(player) = self.player.as_mut() {
            player.speed = (player.speed + delta).clamp(0.25, 2.0);
        }
        let speed = self
            .player
            .as_ref()
            .map(|p| p.speed)
            .unwrap_or(self.ready_speed);
        self.push_toast(format!("Speed {:.2}x", speed), cx);
    }

    pub fn adjust_ready_speed(&mut self, new_speed: f32, cx: &mut Context<Self>) {
        self.ready_speed = new_speed.clamp(0.25, 2.0);
        self.refresh_preview(cx);
    }

    // ------------------------------------------------------------------ settings sliders

    pub fn slider_value(&self, id: SliderId) -> f32 {
        match id {
            SliderId::FallTime => self.settings.note_fall_secs,
            SliderId::Volume => self.settings.volume,
            SliderId::Metronome => self.settings.metronome_volume,
        }
    }

    pub fn slider_range(id: SliderId) -> (f32, f32) {
        match id {
            SliderId::FallTime => (1.2, 5.0),
            SliderId::Volume => (0.0, 1.0),
            SliderId::Metronome => (0.0, 1.0),
        }
    }

    pub fn set_slider_value(&mut self, id: SliderId, value: f32) {
        let (min, max) = Self::slider_range(id);
        let value = value.clamp(min, max);
        match id {
            SliderId::FallTime => {
                self.settings.note_fall_secs = value;
                if self.phase == Phase::Ready
                    && let Some(player) = self.player.as_mut()
                {
                    player.position = -self.settings.note_fall_secs * 0.55;
                }
            }
            SliderId::Volume => {
                self.settings.volume = value;
                self.audio.set_volume(value);
            }
            SliderId::Metronome => self.settings.metronome_volume = value,
        }
    }

    pub fn start_slider_drag(
        &mut self,
        id: SliderId,
        event: &MouseDownEvent,
        width: f32,
        cx: &mut Context<Self>,
    ) {
        self.slider_drag = Some(SliderDrag {
            id,
            start_x: event.position.x,
            start_value: self.slider_value(id),
            width,
        });
        cx.stop_propagation();
        cx.notify();
    }

    pub fn drag_slider(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = &self.slider_drag else {
            return;
        };
        let delta_x = f32::from(event.position.x - drag.start_x);
        let (min, max) = Self::slider_range(drag.id);
        let value = drag.start_value + (delta_x / drag.width) * (max - min);
        let id = drag.id;
        self.set_slider_value(id, value);
        cx.stop_propagation();
        cx.notify();
    }

    pub fn end_slider_drag(&mut self, cx: &mut Context<Self>) {
        if self.slider_drag.take().is_some() {
            self.persist_settings();
            cx.notify();
        }
    }

    pub fn open_settings(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.show_settings = true;
        self.settings_tab = tab;
        self.search_active = false;
        self.keybind_capture = None;
        self.slider_drag = None;
        if self.phase == Phase::Playing {
            self.pause(cx);
        }
        cx.notify();
    }

    // ------------------------------------------------------------------ tick

    /// True while the UI needs display-synced frames: active playback, fading
    /// judgment/key effects, or the live performance overlay. When this is true,
    /// rendering (not the background timer) advances gameplay so every frame shows
    /// a fresh position at the display's refresh rate (no duplicated/jumpy frames).
    pub fn wants_continuous_frames(&self) -> bool {
        (self.screen == Screen::Player && self.phase == Phase::Playing)
            || (!self.show_settings && self.settings.perf_overlay_enabled())
            || (self.screen == Screen::Library && !self.show_settings)
            || !self.key_flashes.is_empty()
            || !self.wrong_key_flashes.is_empty()
            || !self.auto_flashes.is_empty()
            || self
                .player
                .as_ref()
                .is_some_and(|player| player.has_active_animation())
    }

    /// Configured frame-rate cap: `0` means display-synchronized rendering.
    /// Menus/overlays use `menu_fps_limit`; active playback uses `playing_fps_limit`.
    pub fn active_fps_limit(&self) -> u32 {
        if self.screen == Screen::Player && self.phase == Phase::Playing {
            self.settings.playing_fps_limit
        } else {
            self.settings.menu_fps_limit
        }
    }

    pub fn target_frame_interval(&self) -> Option<Duration> {
        let fps = self.active_fps_limit();
        (fps > 0).then(|| Duration::from_secs_f64(1.0 / f64::from(fps)))
    }

    /// Background timer tick: polls MIDI when idle and serves as a fallback clock
    /// when the window is not rendering. While display-synced or vsync-capped frames
    /// are flowing, it stays out of the way so it cannot inject stale positions.
    pub fn on_tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.wants_continuous_frames()
            && now.duration_since(self.last_render) < Duration::from_millis(80)
        {
            return;
        }
        if self.tick_state(cx) {
            cx.notify();
        }
    }

    /// Called once at the start of every render so gameplay and effects advance
    /// using the exact time elapsed since the previous displayed frame.
    pub fn on_render_tick(&mut self, cx: &mut Context<Self>) {
        self.last_render = Instant::now();
        let _ = self.tick_state(cx);
    }

    /// With an FPS cap active, ride the display's vsync callbacks and only mark
    /// the window dirty when the next capped frame is due. Intermediate vsync
    /// callbacks skip drawing/presenting in GPUI instead of rendering and
    /// discarding a frame, giving accurate caps without timer latency.
    pub fn schedule_vsync_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.vsync_tick_scheduled {
            return;
        }
        self.vsync_tick_scheduled = true;
        cx.on_next_frame(window, |this, window, cx| {
            this.vsync_tick_scheduled = false;
            let Some(interval) = this.target_frame_interval() else {
                if this.wants_continuous_frames() {
                    cx.notify();
                }
                return;
            };
            if !this.wants_continuous_frames() {
                return;
            }
            let age = Instant::now().saturating_duration_since(this.last_render);
            // Frame callbacks arrive slightly before the target interval when a
            // vsync slot lands a fraction of a millisecond short; allow a small
            // tolerance so the cap does not fall back a whole frame.
            let tolerance = Duration::from_millis(2).min(interval / 4);
            if age.saturating_add(tolerance) >= interval {
                cx.notify();
            }
            this.schedule_vsync_tick(window, cx);
        });
    }

    fn tick_state(&mut self, cx: &mut Context<Self>) -> bool {
        let now = Instant::now();
        self.now = now;
        let dt = (now - self.last_tick).as_secs_f32().clamp(0.0, 0.1);
        self.last_tick = now;
        let mut notify = false;
        self.perf.sample_hardware(now);

        // MIDI input queue.
        let messages: Vec<MidiMsg> = self.midi_rx.try_iter().collect();
        for msg in messages {
            match msg {
                MidiMsg::NoteOn(pitch, velocity) => self.press_pitch(pitch, velocity, cx),
                MidiMsg::NoteOff(pitch) => self.release_pitch(pitch, cx),
                MidiMsg::Sustain(on) => {
                    self.midi_sustain = on;
                    self.audio.sustain(on);
                }
            }
        }

        // Toast expiry.
        if let Some(toast) = &self.toast
            && now.duration_since(toast.born).as_secs_f32() > 2.6
        {
            self.toast = None;
            notify = true;
        }

        // Key flash decay (user presses, wrong notes and auto-played notes).
        let had_flashes = !self.key_flashes.is_empty()
            || !self.wrong_key_flashes.is_empty()
            || !self.auto_flashes.is_empty();
        self.key_flashes
            .retain(|_, started| now.duration_since(*started).as_secs_f32() < 0.24);
        self.wrong_key_flashes
            .retain(|_, started| now.duration_since(*started).as_secs_f32() < 0.32);
        self.auto_flashes
            .retain(|_, (started, _)| now.duration_since(*started).as_secs_f32() < 0.32);
        if had_flashes {
            notify = true;
        }

        let mut just_finished = false;
        if self.screen == Screen::Player
            && let Some(player) = self.player.as_mut()
        {
            if self.phase == Phase::Playing {
                let song = &self.songs[player.song_idx];
                let events = player.advance(song, dt);
                for event in events {
                    let GameEvent::PlayAuto {
                        pitch,
                        velocity,
                        duration,
                        hand,
                    } = event;
                    self.audio.play_auto(pitch, velocity, duration);
                    self.auto_flashes.insert(pitch, (now, hand));
                }
                if self.metronome_on && player.position >= 0.0 {
                    let beat = (player.position / song.beat_len()).floor() as i64;
                    if beat != self.last_beat {
                        self.last_beat = beat;
                        let accent = beat.rem_euclid(song.time_sig_num.max(1) as i64) == 0;
                        self.audio.click(accent, self.settings.metronome_volume);
                    }
                }
                if player.finished {
                    just_finished = true;
                }
                notify = true;
            } else if player.has_active_animation() {
                notify = true;
            }
            player.tick_animations(dt);
        }

        if just_finished && self.phase == Phase::Playing {
            self.finish_song(cx);
        }

        notify
    }

    // ------------------------------------------------------------------ library filtering

    pub fn filtered_songs(&self) -> Vec<usize> {
        let query = self.search_query.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .songs
            .iter()
            .enumerate()
            .filter(|(_, song)| {
                self.lib_filter
                    .matches(song, self.progress.get(&song.id))
                    && (query.is_empty()
                        || song.title.to_lowercase().contains(&query)
                        || song.composer.to_lowercase().contains(&query)
                        || song.category.to_lowercase().contains(&query))
            })
            .map(|(i, _)| i)
            .collect();
        match self.sort_mode {
            SortMode::Default => {}
            SortMode::Title => indices.sort_by(|&a, &b| {
                self.songs[a]
                    .title
                    .to_lowercase()
                    .cmp(&self.songs[b].title.to_lowercase())
            }),
            SortMode::Difficulty => indices.sort_by(|&a, &b| {
                self.songs[a]
                    .difficulty
                    .cmp(&self.songs[b].difficulty)
                    .then(
                        self.songs[a]
                            .title
                            .to_lowercase()
                            .cmp(&self.songs[b].title.to_lowercase()),
                    )
            }),
            SortMode::Length => indices.sort_by(|&a, &b| {
                self.songs[a]
                    .duration
                    .partial_cmp(&self.songs[b].duration)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
        }
        indices
    }

    pub fn count_for_filter(&self, filter: LibFilter) -> usize {
        self.songs
            .iter()
            .filter(|s| filter.matches(s, self.progress.get(&s.id)))
            .count()
    }
}

impl Drop for SynthApp {
    fn drop(&mut self) {
        display::restore_temporary_mode();
    }
}

