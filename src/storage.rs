//! JSON persistence for settings and per-song progress.

use crate::model::{HIGHEST_PITCH, LOWEST_PITCH, is_black_key};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Default computer-keyboard bindings (pt-PT friendly two-row layout, 24 keys).
/// Each character maps in order to one semitone of the playable range.
pub const DEFAULT_KEYBIND_STRING: &str = "qawsedrftgyhujikolpç+º´~";
pub const DEFAULT_RANGE_START: u8 = 48; // C3
/// Allowed number of working computer-keyboard keys.
pub const MIN_KEYS: usize = 7;
pub const MAX_KEYS: usize = 24;

/// Normalize a typed key for comparisons: one non-whitespace character, lowercased.
pub fn normalize_key(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let mut chars = trimmed.chars();
    let ch = chars.next()?;
    if chars.next().is_some() || ch.is_whitespace() || ch.is_control() {
        return None;
    }
    Some(ch.to_lowercase().collect())
}

/// Human-facing label for a single-character binding (letters uppercased).
pub fn display_key(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut chars = trimmed.chars();
    if let (Some(ch), None) = (chars.next(), chars.next()) {
        ch.to_uppercase().collect()
    } else {
        trimmed.to_string()
    }
}

pub fn default_keybinds() -> Vec<String> {
    DEFAULT_KEYBIND_STRING
        .chars()
        .map(|ch| ch.to_uppercase().collect())
        .collect()
}

pub const THEMES: [(&str, &str); 3] = [
    ("midnight", "Midnight"),
    ("graphite", "Graphite"),
    ("daylight", "Daylight"),
];

/// Frame-rate cap choices in Settings → Display. `0` means display-synchronized
/// (no extra cap beyond the monitor's refresh rate).
pub const FPS_LIMIT_OPTIONS: &[u32] = &[0, 30, 60, 90, 120, 144];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowMode {
    #[default]
    Windowed,
    /// Borderless fullscreen using the current desktop resolution/refresh.
    FullscreenWindow,
    /// Fullscreen that switches the monitor to the chosen resolution/refresh
    /// and restores the desktop mode when leaving.
    FullScreen,
}

impl WindowMode {
    pub fn label(self) -> &'static str {
        match self {
            WindowMode::Windowed => "Windowed",
            WindowMode::FullscreenWindow => "Fullscreen Window",
            WindowMode::FullScreen => "Full Screen",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            WindowMode::Windowed => {
                "Resizable desktop window. Resolution sets the window size."
            }
            WindowMode::FullscreenWindow => {
                "Borderless fullscreen at your desktop resolution and refresh rate."
            }
            WindowMode::FullScreen => {
                "Fullscreen using the selected display resolution and refresh rate. The desktop mode is restored when you exit."
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub volume: f32,
    /// Seconds for a falling note to cross the full playfield. Smaller = faster.
    pub note_fall_secs: f32,
    pub key_labels: bool,
    pub show_keybinds: bool,
    pub note_labels: bool,
    pub finger_hints: bool,
    pub metronome_default: bool,
    pub metronome_volume: f32,
    pub countdown: bool,
    pub practice_highlight: bool,
    pub theme: String,
    pub keyboard_input: bool,
    /// Windowed / borderless fullscreen / display-mode fullscreen.
    pub window_mode: WindowMode,
    /// Resolution (physical display pixels) chosen for windowed size and Full Screen.
    /// `0×0` means Desktop (default window size / current display mode).
    pub resolution_width: u32,
    pub resolution_height: u32,
    /// Refresh rate in Hz for Full Screen; `0` means Auto (desktop rate or best).
    pub refresh_hz: u32,
    /// Frame-rate caps (`0` = display synchronized).
    pub menu_fps_limit: u32,
    pub playing_fps_limit: u32,
    /// MIDI pitch of the first key in the computer-keyboard playable range.
    pub range_start: u8,
    /// Computer-keyboard bindings; slot `i` plays pitch `range_start + i`.
    pub keybinds: Vec<String>,
    pub auto_connect_midi: bool,
    pub midi_device: Option<String>,
    pub imported_paths: Vec<String>,
    /// Optional live performance overlay toggles.
    pub show_fps: bool,
    pub show_memory: bool,
    pub show_gpu: bool,
    pub show_latency: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.75,
            note_fall_secs: 2.6,
            key_labels: true,
            show_keybinds: true,
            note_labels: true,
            finger_hints: true,
            metronome_default: false,
            metronome_volume: 0.6,
            countdown: true,
            practice_highlight: true,
            theme: "midnight".to_string(),
            keyboard_input: true,
            window_mode: WindowMode::Windowed,
            resolution_width: 0,
            resolution_height: 0,
            refresh_hz: 0,
            menu_fps_limit: 0,
            playing_fps_limit: 0,
            range_start: DEFAULT_RANGE_START,
            keybinds: default_keybinds(),
            auto_connect_midi: true,
            midi_device: None,
            imported_paths: Vec::new(),
            show_fps: true,
            show_memory: true,
            show_gpu: true,
            show_latency: true,
        }
    }
}

fn snap_fps_limit(value: u32) -> u32 {
    if value == 0 {
        return 0;
    }
    FPS_LIMIT_OPTIONS
        .iter()
        .copied()
        .filter(|&option| option > 0)
        .min_by_key(|&option| option.abs_diff(value))
        .unwrap_or(value)
}

impl Settings {
    pub fn clamp_all(&mut self) {
        self.volume = self.volume.clamp(0.0, 1.0);
        self.note_fall_secs = self.note_fall_secs.clamp(1.2, 5.0);
        self.metronome_volume = self.metronome_volume.clamp(0.0, 1.0);
        if !THEMES.iter().any(|(id, _)| *id == self.theme) {
            self.theme = "midnight".to_string();
        }
        if self.resolution_width == 0 || self.resolution_height == 0 {
            self.resolution_width = 0;
            self.resolution_height = 0;
            self.refresh_hz = 0;
        } else {
            self.resolution_width = self.resolution_width.clamp(640, 16384);
            self.resolution_height = self.resolution_height.clamp(480, 16384);
        }
        if self.refresh_hz != 0 {
            self.refresh_hz = self.refresh_hz.clamp(24, 360);
        }
        self.menu_fps_limit = snap_fps_limit(self.menu_fps_limit);
        self.playing_fps_limit = snap_fps_limit(self.playing_fps_limit);
        if self.keybinds.is_empty() {
            self.keybinds = default_keybinds();
        }
        if self.keybinds.len() > MAX_KEYS {
            self.keybinds.truncate(MAX_KEYS);
        }
        for key in &mut self.keybinds {
            *key = normalize_key(key)
                .map(|norm| display_key(&norm))
                .unwrap_or_default();
        }
        // Keep the first binding for each physical key; clear duplicates.
        let mut seen: HashSet<String> = HashSet::new();
        for key in &mut self.keybinds {
            if key.is_empty() {
                continue;
            }
            let norm = normalize_key(key).unwrap_or_default();
            if !seen.insert(norm) {
                key.clear();
            }
        }
        if self.keybinds.len() < MIN_KEYS {
            self.extend_keybinds_with_defaults(MIN_KEYS);
        }
        let max_start = self.max_range_start();
        self.range_start = self.range_start.clamp(LOWEST_PITCH, max_start);
    }

    /// Fill keymap slots up to `target` with the first unused default bindings.
    fn extend_keybinds_with_defaults(&mut self, target: usize) {
        let defaults = default_keybinds();
        let mut used: HashSet<String> = self
            .keybinds
            .iter()
            .filter_map(|key| normalize_key(key))
            .collect();
        while self.keybinds.len() < target {
            let next = defaults
                .iter()
                .find(|key| {
                    normalize_key(key)
                        .is_some_and(|norm| !used.contains(&norm))
                })
                .cloned()
                .unwrap_or_default();
            if let Some(norm) = normalize_key(&next) {
                used.insert(norm);
            }
            self.keybinds.push(next);
        }
    }

    /// Resize the working-key range, keeping existing bindings and filling new slots
    /// with unused defaults. Clamps `range_start` so the span stays inside the piano.
    pub fn set_key_count(&mut self, count: usize) {
        let target = count.clamp(MIN_KEYS, MAX_KEYS);
        if target < self.keybinds.len() {
            self.keybinds.truncate(target);
        } else if target > self.keybinds.len() {
            self.extend_keybinds_with_defaults(target);
        }
        self.range_start = self.range_start.clamp(LOWEST_PITCH, self.max_range_start());
    }

    pub fn range_end(&self) -> u8 {
        let span = self.keybinds.len().saturating_sub(1) as u16;
        (self.range_start as u16 + span).min(HIGHEST_PITCH as u16) as u8
    }

    pub fn max_range_start(&self) -> u8 {
        let len = self.keybinds.len().max(1) as i16;
        (HIGHEST_PITCH as i16 - len + 1).clamp(LOWEST_PITCH as i16, HIGHEST_PITCH as i16) as u8
    }

    /// Move the playable range by `delta` semitones, clamped to the 88-key piano.
    /// Returns true when the range actually moved.
    pub fn shift_range(&mut self, delta: i16) -> bool {
        let before = self.range_start;
        let max_start = self.max_range_start() as i16;
        self.range_start =
            (self.range_start as i16 + delta).clamp(LOWEST_PITCH as i16, max_start) as u8;
        self.range_start != before
    }

    /// The white/black key signature covered by the configured keymap starting at
    /// `start`. Two placements with the same signature preserve the physical key
    /// layout (for example a 7-key range that starts on C matches one that starts on G).
    fn range_pattern(&self, start: i16) -> Vec<bool> {
        let len = self.keybinds.len().max(1) as i16;
        (0..len)
            .map(|i| is_black_key((start + i).rem_euclid(12) as u8))
            .collect()
    }

    /// Signed semitone distance to the next placement of the configured key pattern
    /// in `direction` (-1 or +1). This can be shorter than a full octave when the
    /// range spans fewer than 11 semitones (7 keys: C -> G is +7, G -> C is +5).
    pub fn pattern_jump_delta(&self, direction: i16) -> i16 {
        let dir = direction.signum();
        if dir == 0 {
            return 0;
        }
        let current = self.range_pattern(self.range_start as i16);
        for delta in 1..=24i16 {
            let candidate = self.range_start as i16 + dir * delta;
            if self.range_pattern(candidate) == current {
                return dir * delta;
            }
        }
        dir * 12
    }

    /// Jump the playable range to the next placement that matches the configured
    /// key pattern (same white/black layout) in `direction` (-1 or +1). Returns true
    /// when a matching placement exists inside the 88-key piano and the range moved.
    pub fn shift_range_pattern(&mut self, direction: i16) -> bool {
        let delta = self.pattern_jump_delta(direction);
        if delta == 0 {
            return false;
        }
        let target = self.range_start as i16 + delta;
        let max_start = self.max_range_start() as i16;
        if target < LOWEST_PITCH as i16 || target > max_start {
            return false;
        }
        self.range_start = target as u8;
        true
    }

    /// The computer-keyboard binding for a piano pitch, if that key is playable.
    pub fn keybind_for_pitch(&self, pitch: u8) -> Option<&str> {
        let idx = pitch as i16 - self.range_start as i16;
        if idx < 0 {
            return None;
        }
        self.keybinds
            .get(idx as usize)
            .map(String::as_str)
            .filter(|label| !label.is_empty())
    }

    /// Which of the 88 piano pitches the user can currently play. With computer
    /// keyboard input every key is free, but for this input only bound slots in the
    /// working range are playable; everything else auto-plays.
    pub fn perf_overlay_enabled(&self) -> bool {
        self.show_fps || self.show_memory || self.show_gpu || self.show_latency
    }

    pub fn playable_mask(&self) -> [bool; 88] {
        let mut mask = [false; 88];
        for pitch in LOWEST_PITCH..=HIGHEST_PITCH {
            mask[(pitch - LOWEST_PITCH) as usize] =
                !self.keyboard_input || self.keybind_for_pitch(pitch).is_some();
        }
        mask
    }

    /// Pitch produced by a computer key, if it is bound inside the playable range.
    pub fn pitch_for_key(&self, raw: &str) -> Option<u8> {
        let target = normalize_key(raw)?;
        let idx = self
            .keybinds
            .iter()
            .position(|label| normalize_key(label).as_deref() == Some(target.as_str()))?;
        let pitch = self.range_start as u16 + idx as u16;
        (pitch <= HIGHEST_PITCH as u16).then_some(pitch as u8)
    }

    /// Bind `raw` to range slot `idx`, swapping with any slot that already used the key.
    /// `raw == None` clears the slot (key is unbound).
    pub fn assign_keybind(&mut self, idx: usize, raw: Option<&str>) -> bool {
        if idx >= self.keybinds.len() {
            return false;
        }
        let Some(norm) = raw.and_then(normalize_key) else {
            self.keybinds[idx].clear();
            return true;
        };
        let display = display_key(&norm);
        if let Some(other) = self
            .keybinds
            .iter()
            .position(|label| normalize_key(label).as_deref() == Some(norm.as_str()))
        {
            if other != idx {
                self.keybinds.swap(idx, other);
            } else {
                self.keybinds[idx] = display;
            }
        } else {
            self.keybinds[idx] = display;
        }
        true
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SongProgress {
    pub best_score: u32,
    pub best_accuracy: f32,
    pub stars: u8,
    pub best_combo: u32,
    pub plays: u32,
    pub favorite: bool,
    pub completed: bool,
    pub practice_passes: u32,
}

impl SongProgress {
    pub fn has_played(&self) -> bool {
        self.plays > 0 || self.completed || self.best_score > 0
    }
}

pub const APP_DATA_DIR_NAME: &str = "OpenKeySynth";
const LEGACY_DATA_DIR_NAME: &str = "gpui-synth";

fn platform_data_root() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.trim().is_empty()
    {
        return PathBuf::from(appdata);
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".local/share");
    }
    PathBuf::new()
}

pub fn data_dir() -> PathBuf {
    let root = platform_data_root();
    if root.as_os_str().is_empty() {
        PathBuf::from(".openkeysynth")
    } else {
        root.join(APP_DATA_DIR_NAME)
    }
}

fn legacy_data_dir() -> PathBuf {
    let root = platform_data_root();
    if root.as_os_str().is_empty() {
        PathBuf::from(".gpui-synth")
    } else {
        root.join(LEGACY_DATA_DIR_NAME)
    }
}

/// Read from the current data folder, falling back to the legacy `gpui-synth`
/// folder so existing settings/progress survive the rename. New writes always
/// go to the current folder.
fn read_with_legacy<T: serde::de::DeserializeOwned>(file: &str) -> Option<T> {
    read_json(&data_dir().join(file)).or_else(|| read_json(&legacy_data_dir().join(file)))
}

pub fn load_settings() -> Settings {
    let mut settings: Settings = read_with_legacy("settings.json").unwrap_or_default();
    settings.clamp_all();
    settings
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    write_json(&data_dir().join("settings.json"), settings)
}

pub fn load_progress() -> HashMap<String, SongProgress> {
    read_with_legacy("progress.json").unwrap_or_default()
}

pub fn save_progress(progress: &HashMap<String, SongProgress>) -> Result<(), String> {
    write_json(&data_dir().join("progress.json"), progress)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Could not create data folder: {e}"))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| format!("Could not encode JSON: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("Could not write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_fps_settings_clamp() {
        let mut s = Settings::default();
        assert_eq!(s.window_mode, WindowMode::Windowed);
        assert_eq!(s.resolution_width, 0);
        assert_eq!(s.menu_fps_limit, 0);
        assert_eq!(s.playing_fps_limit, 0);

        s.window_mode = WindowMode::FullScreen;
        s.resolution_width = 1920;
        s.resolution_height = 1080;
        s.refresh_hz = 999;
        s.menu_fps_limit = 17;
        s.playing_fps_limit = 137;
        s.clamp_all();
        assert_eq!(s.refresh_hz, 360);
        assert_eq!(s.menu_fps_limit, 30);
        assert_eq!(s.playing_fps_limit, 144);

        // Half-specified resolutions and their refresh rate are cleared.
        s.resolution_width = 1920;
        s.resolution_height = 0;
        s.refresh_hz = 60;
        s.clamp_all();
        assert_eq!((s.resolution_width, s.resolution_height), (0, 0));
        assert_eq!(s.refresh_hz, 0);

        // Old settings files without the new fields load with safe defaults.
        let legacy: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.window_mode, WindowMode::Windowed);
        assert_eq!(legacy.menu_fps_limit, 0);
        assert_eq!(legacy.playing_fps_limit, 0);
    }

    #[test]
    fn settings_roundtrip_and_clamp() {
        let dir = std::env::temp_dir().join(format!("openkeysynth-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.volume = 2.5;
        s.note_fall_secs = 0.1;
        s.theme = "bogus".into();
        s.clamp_all();
        assert_eq!(s.volume, 1.0);
        assert_eq!(s.note_fall_secs, 1.2);
        assert_eq!(s.theme, "midnight");
        assert_eq!(s.range_start, DEFAULT_RANGE_START);
        assert_eq!(s.keybinds.len(), 24);
        write_json(&path, &s).unwrap();
        let loaded: Settings = read_json(&path).unwrap();
        assert_eq!(loaded.theme, "midnight");
        assert_eq!(loaded.volume, 1.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_keymap_and_range_lookup() {
        let mut s = Settings::default();
        s.clamp_all();
        assert_eq!(s.keybinds.len(), 24);
        assert_eq!(s.range_start, 48);
        assert_eq!(s.range_end(), 71); // C3–B4
        assert_eq!(s.keybinds[0], "Q");
        assert_eq!(s.keybinds[5], "D");
        assert_eq!(s.keybinds[19], "Ç");
        assert_eq!(s.keybinds[20], "+");
        assert_eq!(s.keybinds[21], "º");
        assert_eq!(s.keybinds[22], "´");
        assert_eq!(s.keybinds[23], "~");
        assert_eq!(s.pitch_for_key("q"), Some(48));
        assert_eq!(s.pitch_for_key("Q"), Some(48));
        assert_eq!(s.pitch_for_key("ç"), Some(67));
        assert_eq!(s.pitch_for_key("~"), Some(71));
        assert_eq!(s.pitch_for_key("z"), None);
        assert_eq!(s.keybind_for_pitch(48), Some("Q"));
        assert_eq!(s.keybind_for_pitch(71), Some("~"));
        assert_eq!(s.keybind_for_pitch(47), None);
        assert_eq!(s.keybind_for_pitch(72), None);
        // Old settings files without the new fields fall back to defaults.
        let legacy: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.keybinds.len(), 24);
        assert_eq!(legacy.range_start, 48);
    }

    #[test]
    fn range_shifting_and_key_rebinding() {
        let mut s = Settings::default();
        s.clamp_all();
        assert!(s.shift_range(-12));
        assert_eq!(s.range_start, 36);
        assert_eq!(s.pitch_for_key("q"), Some(36));
        assert!(s.shift_range(1000));
        assert_eq!(s.range_start, 85); // 85..108 stays inside the 88-key piano
        assert_eq!(s.range_end(), 108);
        assert!(s.shift_range(-1000));
        assert_eq!(s.range_start, 21); // A0
        assert_eq!(s.range_end(), 44);
        s.range_start = 48;
        // Binding a key that is already used swaps the two slots.
        assert!(s.assign_keybind(0, Some("~")));
        assert_eq!(s.keybinds[0], "~");
        assert_eq!(s.keybinds[23], "Q");
        assert_eq!(s.pitch_for_key("~"), Some(48));
        assert_eq!(s.pitch_for_key("q"), Some(71));
        // Clearing a slot makes that piano key unplayable.
        assert!(s.assign_keybind(5, None));
        assert_eq!(s.keybind_for_pitch(53), None);
        assert_eq!(s.pitch_for_key("d"), None);
        assert_eq!(s.keybind_for_pitch(54), Some("R"));
    }

    #[test]
    fn key_count_bounds_and_expansion() {
        let mut s = Settings::default();
        s.clamp_all();
        s.set_key_count(7);
        assert_eq!(s.keybinds.len(), 7);
        assert_eq!(s.keybinds[6], "R");
        assert_eq!(s.range_end(), 54);
        // At seven keys the range can reach the top of the piano.
        assert!(s.shift_range(1000));
        assert_eq!(s.range_start, 102);
        assert_eq!(s.range_end(), 108);
        // Expanding clamps the start down and fills every new slot uniquely.
        s.set_key_count(24);
        assert_eq!(s.keybinds.len(), 24);
        assert_eq!(s.range_start, 85);
        assert_eq!(s.range_end(), 108);
        let unique: HashSet<String> = s
            .keybinds
            .iter()
            .filter_map(|key| normalize_key(key))
            .collect();
        assert_eq!(unique.len(), 24);
        // Customized bindings survive resizing; new slots take unused defaults.
        s.range_start = 48;
        s.set_key_count(7);
        assert!(s.assign_keybind(0, Some("z")));
        s.set_key_count(8);
        assert_eq!(s.keybinds[0], "Z");
        assert_eq!(s.keybinds[7], "Q");
        // Out-of-bound counts loaded from disk clamp into 7..=24.
        s.keybinds.truncate(3);
        s.clamp_all();
        assert_eq!(s.keybinds.len(), 7);
        s.keybinds = vec!["q".to_string(); 30];
        s.clamp_all();
        assert_eq!(s.keybinds.len(), 24);
    }

    #[test]
    fn playable_mask_follows_bound_range() {
        let mut s = Settings::default();
        let mask = s.playable_mask();
        assert!(mask[(48 - 21) as usize]); // C3, first bound key
        assert!(mask[(48 + 23 - 21) as usize]); // B4, last default bound key
        assert!(!mask[(48 + 24 - 21) as usize]); // C5, outside the 24-key range
        // Unbinding a slot makes that key unplayable.
        s.assign_keybind(0, None);
        assert!(!s.playable_mask()[(48 - 21) as usize]);
        // With computer-keyboard input disabled, the full piano is playable.
        s.keyboard_input = false;
        assert!(s.playable_mask().iter().all(|&v| v));
    }

    #[test]
    fn jump_moves_to_next_key_pattern_placement() {
        let mut s = Settings::default();
        s.clamp_all();
        s.set_key_count(17);
        assert_eq!(s.keybinds.len(), 17);
        assert_eq!(s.range_start, 48);
        assert_eq!(s.range_end(), 64); // C3–E4
        assert_eq!(s.pattern_jump_delta(1), 12);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 60); // C4–E5, same white/black key pattern
        assert_eq!(s.range_end(), 76);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 72); // C5–E6
        assert_eq!(s.range_end(), 88);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 84); // C6–E7
        assert_eq!(s.range_end(), 100);
        // No next matching placement fits inside the piano.
        assert!(!s.shift_range_pattern(1));
        assert_eq!(s.range_start, 84);
        assert!(s.shift_range_pattern(-1));
        assert_eq!(s.range_start, 72);
        // 24 keys behaves the same: octave-aligned jumps, not 24-semitone skips.
        s.range_start = 48;
        s.set_key_count(24);
        assert_eq!(s.pattern_jump_delta(1), 12);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 60); // C4–B5
        assert_eq!(s.range_end(), 83);
        // A 7-key pattern repeats sooner (C -> G: +7, G -> C: +5).
        s.range_start = 48;
        s.set_key_count(7);
        assert_eq!(s.pattern_jump_delta(1), 7);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 55); // G3–C#4
        assert_eq!(s.pattern_jump_delta(1), 5);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 60); // C4–F#4
        // Starting on an unaligned pitch still snaps to the next matching layout.
        s.range_start = 49;
        assert_eq!(s.pattern_jump_delta(1), 7);
        assert!(s.shift_range_pattern(1));
        assert_eq!(s.range_start, 56);
    }

    #[test]
    fn progress_roundtrip() {
        let dir = std::env::temp_dir().join(format!("openkeysynth-progress-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("progress.json");
        let mut map = HashMap::new();
        map.insert(
            "ode-to-joy".to_string(),
            SongProgress {
                best_score: 5400,
                best_accuracy: 0.91,
                stars: 2,
                best_combo: 23,
                plays: 4,
                favorite: true,
                completed: true,
                ..Default::default()
            },
        );
        write_json(&path, &map).unwrap();
        let loaded: HashMap<String, SongProgress> = read_json(&path).unwrap();
        let p = loaded.get("ode-to-joy").unwrap();
        assert_eq!(p.best_score, 5400);
        assert_eq!(p.stars, 2);
        assert!(p.favorite);
        assert!(p.has_played());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
