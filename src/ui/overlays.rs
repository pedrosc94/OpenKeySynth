//! Modal overlays: ready screen, pause, results, settings and toast.

use crate::app::{SettingsTab, SliderId, SynthApp};
use crate::game::{format_time, Judge, Phase, PlayMode};
use crate::model::{is_black_key, note_name, Hand, HandFilter};
use crate::storage::{
    FPS_LIMIT_OPTIONS, MAX_KEYS, MIN_KEYS, Settings, THEMES, WindowMode,
};
use crate::theme::{Palette, c, ca, judge_color};
use crate::ui::{
    BtnKind, button, hand_dot, icon, icon_button, keycap, range_button, toggle_switch,
};
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, SharedString,
    div, linear_color_stop, linear_gradient, px, relative,
};

#[derive(Clone, Copy)]
pub enum ToggleField {
    NoteLabels,
    KeyLabels,
    ShowKeybinds,
    FingerHints,
    PracticeHighlight,
    Countdown,
    MetronomeDefault,
    KeyboardInput,
    ShowFps,
    ShowMemory,
    ShowGpu,
    ShowLatency,
}

impl ToggleField {
    fn get(self, s: &Settings) -> bool {
        match self {
            ToggleField::NoteLabels => s.note_labels,
            ToggleField::KeyLabels => s.key_labels,
            ToggleField::ShowKeybinds => s.show_keybinds,
            ToggleField::FingerHints => s.finger_hints,
            ToggleField::PracticeHighlight => s.practice_highlight,
            ToggleField::Countdown => s.countdown,
            ToggleField::MetronomeDefault => s.metronome_default,
            ToggleField::KeyboardInput => s.keyboard_input,
            ToggleField::ShowFps => s.show_fps,
            ToggleField::ShowMemory => s.show_memory,
            ToggleField::ShowGpu => s.show_gpu,
            ToggleField::ShowLatency => s.show_latency,
        }
    }

    fn set(self, s: &mut Settings, value: bool) {
        match self {
            ToggleField::NoteLabels => s.note_labels = value,
            ToggleField::KeyLabels => s.key_labels = value,
            ToggleField::ShowKeybinds => s.show_keybinds = value,
            ToggleField::FingerHints => s.finger_hints = value,
            ToggleField::PracticeHighlight => s.practice_highlight = value,
            ToggleField::Countdown => s.countdown = value,
            ToggleField::MetronomeDefault => s.metronome_default = value,
            ToggleField::KeyboardInput => s.keyboard_input = value,
            ToggleField::ShowFps => s.show_fps = value,
            ToggleField::ShowMemory => s.show_memory = value,
            ToggleField::ShowGpu => s.show_gpu = value,
            ToggleField::ShowLatency => s.show_latency = value,
        }
    }
}

impl SynthApp {
    pub fn render_overlays(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if self.show_settings {
            out.push(self.render_settings_modal(cx));
        } else if self.screen == crate::app::Screen::Player {
            match self.phase {
                Phase::Ready => out.push(self.render_ready_overlay(cx)),
                Phase::Paused => out.push(self.render_pause_overlay(cx)),
                Phase::Finished => out.push(self.render_results_overlay(cx)),
                Phase::Playing => {}
            }
        }
        if !self.show_settings && self.settings.perf_overlay_enabled() {
            out.push(self.render_perf_overlay());
        }
        if let Some(toast) = &self.toast {
            let pal = self.palette;
            out.push(
                div()
                    .absolute()
                    .top(px(16.0))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .h(px(36.0))
                            .px_4()
                            .rounded_full()
                            .bg(c(pal.panel))
                            .border_1()
                            .border_color(c(pal.border_strong))
                            .shadow_lg()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c(pal.text))
                            .child(toast.message.clone()),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    fn render_perf_overlay(&self) -> AnyElement {
        let pal = self.palette;
        let mut entries: Vec<AnyElement> = Vec::new();
        let mut push = |label: &'static str, value: String, color: gpui::Rgba| {
            entries.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.text_dim))
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color)
                            .child(value),
                    )
                    .into_any_element(),
            );
        };
        if self.settings.show_fps {
            let fps = self.perf.fps;
            let color = if fps >= 55.0 {
                pal.success
            } else if fps >= 30.0 {
                pal.warning
            } else {
                pal.error
            };
            push("FPS", format!("{fps:.0}"), c(color));
        }
        if self.settings.show_latency {
            let ms = self.perf.frame_ms;
            let color = if ms <= 20.0 {
                pal.success
            } else if ms <= 34.0 {
                pal.warning
            } else {
                pal.error
            };
            push("LATENCY", format!("{ms:.1} ms"), c(color));
        }
        if self.settings.show_memory {
            let mem = self.perf.memory_mb;
            let text = if mem > 0.0 {
                format!("{mem:.0} MB")
            } else {
                "—".to_string()
            };
            push("MEM", text, c(pal.text));
        }
        if self.settings.show_gpu {
            let text = self
                .perf
                .gpu_pct
                .map(|p| format!("{p:.0}%"))
                .unwrap_or_else(|| "—".to_string());
            push("GPU", text, c(pal.text));
        }

        div()
            .absolute()
            .right(px(12.0))
            .when(self.screen == crate::app::Screen::Player, |this| {
                // Top-right of the playfield, clear of both the header controls and keyboard.
                this.top(px(112.0))
            })
            .when(self.screen != crate::app::Screen::Player, |this| {
                this.top(px(8.0))
            })
            .flex()
            .items_center()
            .gap_3()
            .h(px(28.0))
            .px_3()
            .rounded_full()
            .bg(ca(pal.panel, 0.9))
            .border_1()
            .border_color(ca(pal.border_strong, 0.95))
            .shadow_lg()
            .occlude()
            .children(entries)
            .into_any_element()
    }

    // ------------------------------------------------------------------ ready

    fn render_ready_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song_idx = player.song_idx;
        let song = &self.songs[song_idx];
        let title = song.title.clone();
        let composer = song.composer.clone();
        let description = song.description.clone();
        let meta = format!(
            "Lv {} · {}  ·  {}  ·  {} BPM  ·  {} notes",
            song.difficulty,
            song.difficulty_label(),
            format_time(song.duration),
            song.bpm.round() as i32,
            song.notes.len()
        );
        let category = song.category.clone();
        let ready_mode = self.ready_mode;
        let ready_hand = self.ready_hand;
        let ready_speed = self.ready_speed;
        let note_labels = self.settings.note_labels;
        let ready_keybinds = self.settings.show_keybinds;
        let finger_hints = self.settings.finger_hints;
        let metronome_on = self.metronome_on;
        let range_start = self.settings.range_start;
        let range_end = self.settings.range_end();
        let range_len = self.settings.keybinds.len();
        let jump_down = self.settings.pattern_jump_delta(-1).abs();
        let jump_up = self.settings.pattern_jump_delta(1);
        let range_label = format!("{} – {}", note_name(range_start), note_name(range_end));
        let (out_of_range, song_span) = {
            let mut out = 0usize;
            let mut min_pitch = u8::MAX;
            let mut max_pitch = 0u8;
            // Only notes you have to play matter: the other hand (and Watched songs)
            // are played automatically by the app.
            if self.settings.keyboard_input && ready_mode != PlayMode::Watch {
                for note in &song.notes {
                    if !ready_hand.includes(note.hand) {
                        continue;
                    }
                    if self.settings.keybind_for_pitch(note.pitch).is_none() {
                        out += 1;
                        min_pitch = min_pitch.min(note.pitch);
                        max_pitch = max_pitch.max(note.pitch);
                    }
                }
            }
            if out > 0 {
                (
                    out,
                    Some(format!(
                        "needs {}–{}",
                        note_name(min_pitch),
                        note_name(max_pitch)
                    )),
                )
            } else {
                (0, None)
            }
        };

        let modes = [
            (PlayMode::Watch, "icons/play.svg", "mode-watch"),
            (PlayMode::Practice, "icons/target.svg", "mode-practice"),
            (PlayMode::Performance, "icons/trophy.svg", "mode-perform"),
        ];
        let mut mode_cards = Vec::new();
        for (mode, icon_path, id) in modes {
            let selected = ready_mode == mode;
            mode_cards.push(
                div()
                    .id(id)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .gap_2()
                    .p_4()
                    .rounded_xl()
                    .border_2()
                    .border_color(c(if selected { pal.accent } else { pal.border }))
                    .bg(c(if selected { pal.accent_soft } else { pal.panel_alt }))
                    .cursor_pointer()
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ready_mode = mode;
                        this.refresh_preview(cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(36.0))
                                    .rounded_lg()
                                    .bg(c(if selected {
                                        pal.accent
                                    } else {
                                        pal.panel_hover
                                    }))
                                    .child(icon(
                                        icon_path,
                                        18.0,
                                        if selected {
                                            c(0xffffff)
                                        } else {
                                            c(pal.text_muted)
                                        },
                                    )),
                            )
                            .when(selected, |this| {
                                this.child(icon("icons/check.svg", 16.0, c(pal.accent_hover)))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(14.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.text))
                            .child(mode.label()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .line_clamp(2)
                            .child(mode.description()),
                    )
                    .into_any_element(),
            );
        }

        let mut hand_chips = Vec::new();
        for hand in [HandFilter::Both, HandFilter::Left, HandFilter::Right] {
            let selected = ready_hand == hand;
            hand_chips.push(
                div()
                    .id(match hand {
                        HandFilter::Both => "hand-both",
                        HandFilter::Left => "hand-left",
                        HandFilter::Right => "hand-right",
                    })
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(32.0))
                    .px_3()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(c(if selected { pal.accent } else { pal.panel_alt }))
                    .text_color(if selected {
                        c(0xffffff)
                    } else {
                        c(pal.text_muted)
                    })
                    .border_1()
                    .border_color(c(if selected { pal.accent } else { pal.border }))
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ready_hand = hand;
                        this.refresh_preview(cx);
                    }))
                    .child(match hand {
                        HandFilter::Both => div()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(hand_dot(Hand::Left, 6.0, &pal))
                            .child(hand_dot(Hand::Right, 6.0, &pal))
                            .into_any_element(),
                        HandFilter::Left => hand_dot(Hand::Left, 6.0, &pal).into_any_element(),
                        HandFilter::Right => hand_dot(Hand::Right, 6.0, &pal).into_any_element(),
                    })
                    .child(hand.label())
                    .into_any_element(),
            );
        }

        let mut speed_chips = Vec::new();
        for speed in [0.5f32, 0.75, 1.0, 1.25, 1.5] {
            let selected = (ready_speed - speed).abs() < 0.001;
            speed_chips.push(
                div()
                    .id(SharedString::from(format!("ready-speed-{}", (speed * 100.0) as i32)))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .h(px(32.0))
                    .w(px(54.0))
                    .rounded_lg()
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(c(if selected { pal.accent } else { pal.panel_alt }))
                    .text_color(if selected {
                        c(0xffffff)
                    } else {
                        c(pal.text_muted)
                    })
                    .border_1()
                    .border_color(c(if selected { pal.accent } else { pal.border }))
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.adjust_ready_speed(speed, cx);
                    }))
                    .child(format!("{speed:.2}×"))
                    .into_any_element(),
            );
        }

        let card = div()
            .flex()
            .flex_col()
            .w(px(840.0))
            .gap_5()
            .p_6()
            .rounded_xl()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border_strong))
            .shadow_xl()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.accent_hover))
                                    .child(category.to_uppercase()),
                            )
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c(pal.text))
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(c(pal.text_muted))
                                    .child(composer),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(pal.text_dim))
                                    .mt_1()
                                    .child(meta),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(pal.text_muted))
                                    .line_clamp(2)
                                    .child(description),
                            ),
                    )
                    .child(icon_button(
                        "ready-close",
                        "icons/close.svg",
                        34.0,
                        17.0,
                        false,
                        &pal,
                        cx.listener(|this, _, window, cx| this.back_to_library(window, cx)),
                    )),
            )
            .child(div().flex().gap_3().children(mode_cards))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .w(px(64.0))
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text_dim))
                                    .child("HANDS"),
                            )
                            .child(div().flex().gap_2().children(hand_chips))
                            .when_some(
                                match ready_hand {
                                    HandFilter::Both => None,
                                    HandFilter::Left => Some(Hand::Right),
                                    HandFilter::Right => Some(Hand::Left),
                                },
                                |this, other| {
                                    this.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .ml_2()
                                            .child(hand_dot(other, 7.0, &pal))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(c(pal.text_muted))
                                                    .child(format!(
                                                        "{} auto-plays for you",
                                                        other.label()
                                                    )),
                                            ),
                                    )
                                },
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .w(px(64.0))
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text_dim))
                                    .child("SPEED"),
                            )
                            .child(div().flex().gap_2().children(speed_chips)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .w(px(64.0))
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text_dim))
                                    .child("KEYS"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(range_button(
                                        "ready-range-set-down",
                                        format!("−{jump_down}"),
                                        &pal,
                                        cx.listener(|this, _, _, cx| {
                                            this.shift_key_range_pattern(-1, cx)
                                        }),
                                    ))
                                    .child(range_button(
                                        "ready-range-down",
                                        "−1",
                                        &pal,
                                        cx.listener(|this, _, _, cx| this.shift_key_range(-1, cx)),
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .h(px(30.0))
                                            .px_3()
                                            .rounded_lg()
                                            .bg(c(pal.panel_alt))
                                            .border_1()
                                            .border_color(c(pal.border))
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c(pal.text))
                                            .child(range_label)
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::NORMAL)
                                                    .text_color(c(pal.text_dim))
                                                    .child(format!("{range_len} keys")),
                                            ),
                                    )
                                    .child(range_button(
                                        "ready-range-up",
                                        "+1",
                                        &pal,
                                        cx.listener(|this, _, _, cx| this.shift_key_range(1, cx)),
                                    ))
                                    .child(range_button(
                                        "ready-range-set-up",
                                        format!("+{jump_up}"),
                                        &pal,
                                        cx.listener(|this, _, _, cx| {
                                            this.shift_key_range_pattern(1, cx)
                                        }),
                                    ))
                                    .when(out_of_range > 0, |this| {
                                        let span = song_span.clone().unwrap_or_default();
                                        this.child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .ml_2()
                                                .child(div().size(px(6.0)).rounded_full().bg(c(pal.warning)))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(c(pal.warning))
                                                        .child(format!(
                                                            "{out_of_range} notes outside range auto-play ({span})"
                                                        )),
                                                ),
                                        )
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(mini_toggle(
                        "ready-toggle-names",
                        "Note names",
                        note_labels,
                        pal,
                        cx,
                        |this| this.settings.note_labels = !this.settings.note_labels,
                    ))
                    .child(mini_toggle(
                        "ready-toggle-keybinds",
                        "Keybinds",
                        ready_keybinds,
                        pal,
                        cx,
                        |this| this.settings.show_keybinds = !this.settings.show_keybinds,
                    ))
                    .child(mini_toggle(
                        "ready-toggle-fingers",
                        "Finger hints",
                        finger_hints,
                        pal,
                        cx,
                        |this| this.settings.finger_hints = !this.settings.finger_hints,
                    ))
                    .child(mini_toggle(
                        "ready-toggle-metro",
                        "Metronome",
                        metronome_on,
                        pal,
                        cx,
                        |this| this.metronome_on = !this.metronome_on,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .pt_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .text_color(c(pal.text_dim))
                            .child(keycap("Space", &pal))
                            .child("start")
                            .child(keycap("Ctrl+E", &pal))
                            .child("mode")
                            .child(keycap("Ctrl+H", &pal))
                            .child("hands")
                            .child(keycap("Esc", &pal))
                            .child("back"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(button(
                                "ready-back",
                                "Back",
                                BtnKind::Secondary,
                                &pal,
                                cx.listener(|this, _, window, cx| {
                                    this.back_to_library(window, cx);
                                }),
                            ))
                            .child(
                                div()
                                    .id("ready-start")
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .h(px(40.0))
                                    .px_6()
                                    .rounded_lg()
                                    .bg(c(pal.accent))
                                    .text_color(c(0xffffff))
                                    .cursor_pointer()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .hover(|s| s.bg(c(pal.accent_hover)))
                                    .on_click(cx.listener(|this, _, _, cx| this.start_ready(cx)))
                                    .child(icon("icons/play.svg", 15.0, c(0xffffff)))
                                    .child("Start"),
                            ),
                    ),
            );

        backdrop(pal, card, 0.6)
    }

    // ------------------------------------------------------------------ pause

    fn render_pause_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song = &self.songs[player.song_idx];
        let title = song.title.clone();
        let mode = player.mode;
        let progress = (player.progress(song) * 100.0).round() as i32;
        let accuracy = (player.accuracy() * 100.0).round() as i32;

        let card = div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(510.0))
            .gap_4()
            .p_6()
            .rounded_xl()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border_strong))
            .shadow_xl()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(54.0))
                    .rounded_full()
                    .bg(c(pal.accent_soft))
                    .child(icon("icons/pause.svg", 24.0, c(pal.accent_hover))),
            )
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Paused"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(c(pal.text_muted))
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_6()
                    .w_full()
                    .py_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .child(pause_stat("MODE", mode.short_label().to_string(), pal))
                    .child(pause_stat("PROGRESS", format!("{progress}%"), pal))
                    .child(pause_stat("ACCURACY", format!("{accuracy}%"), pal)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(button(
                        "pause-resume",
                        "Resume",
                        BtnKind::Primary,
                        &pal,
                        cx.listener(|this, _, _, cx| this.resume(cx)),
                    ))
                    .child(button(
                        "pause-restart",
                        "Restart",
                        BtnKind::Secondary,
                        &pal,
                        cx.listener(|this, _, _, cx| this.restart_song(cx)),
                    ))
                    .child(button(
                        "pause-settings",
                        "Settings",
                        BtnKind::Secondary,
                        &pal,
                        cx.listener(|this, _, _, cx| this.open_settings(SettingsTab::General, cx)),
                    ))
                    .child(button(
                        "pause-back",
                        "Library",
                        BtnKind::Ghost,
                        &pal,
                        cx.listener(|this, _, window, cx| this.back_to_library(window, cx)),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(c(pal.text_dim))
                    .child(keycap("Space", &pal))
                    .child("resume")
                    .child(keycap("Ctrl+R", &pal))
                    .child("restart")
                    .child(keycap("Esc", &pal))
                    .child("library"),
            );

        backdrop(pal, card, 0.55)
    }

    // ------------------------------------------------------------------ results

    fn render_results_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let Some(summary) = self.result.clone() else {
            return div().into_any_element();
        };
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song_idx = player.song_idx;
        let song = &self.songs[song_idx];
        let title = song.title.clone();
        let total_songs = self.songs.len();
        let next_idx = (song_idx + 1) % total_songs.max(1);
        let accuracy = (summary.accuracy * 100.0).round() as i32;

        let heading = match summary.mode {
            PlayMode::Performance => "Performance Complete",
            PlayMode::Practice => "Practice Complete",
            PlayMode::Watch => "Song Complete",
        };

        let mut card = div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(600.0))
            .gap_4()
            .p_6()
            .rounded_xl()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border_strong))
            .shadow_xl()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(54.0))
                    .rounded_full()
                    .bg(c(pal.accent_soft))
                    .child(icon(
                        if summary.mode == PlayMode::Performance {
                            "icons/trophy.svg"
                        } else {
                            "icons/check.svg"
                        },
                        26.0,
                        c(pal.accent_hover),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(22.0))
                            .font_weight(FontWeight::BOLD)
                            .child(heading),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(c(pal.text_muted))
                            .child(title),
                    ),
            );

        match summary.mode {
            PlayMode::Performance => {
                card = card
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .children((0..3).map(|i| {
                                icon(
                                    "icons/star.svg",
                                    if i < summary.stars as usize { 34.0 } else { 28.0 },
                                    if i < summary.stars as usize {
                                        c(pal.gold)
                                    } else {
                                        ca(pal.text_dim, 0.3)
                                    },
                                )
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(44.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c(pal.text))
                                    .child(summary.score.to_string()),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(c(pal.text_muted))
                                    .pb_2()
                                    .child("points"),
                            ),
                    );
                if summary.new_best && summary.score > 0 {
                    card = card.child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(26.0))
                            .px_3()
                            .rounded_full()
                            .bg(ca(pal.gold, 0.16))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.gold))
                            .child("New personal best!"),
                    );
                }
                card = card.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_2()
                        .w_full()
                        .child(result_stat(
                            "PERFECT",
                            summary.counts[Judge::Perfect.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Perfect)),
                        ))
                        .child(result_stat(
                            "GOOD",
                            summary.counts[Judge::Good.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Good)),
                        ))
                        .child(result_stat(
                            "OK",
                            summary.counts[Judge::Ok.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Ok)),
                        ))
                        .child(result_stat(
                            "MISS",
                            summary.counts[Judge::Miss.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Miss)),
                        ))
                        .child(result_stat(
                            "WRONG",
                            summary.counts[Judge::Wrong.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Wrong)),
                        ))
                        .child(result_stat(
                            "ACCURACY",
                            format!("{accuracy}%"),
                            pal,
                            c(pal.text),
                        ))
                        .child(result_stat(
                            "MAX COMBO",
                            format!("×{}", summary.max_combo),
                            pal,
                            c(pal.text),
                        )),
                );
            }
            PlayMode::Practice => {
                card = card.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_2()
                        .w_full()
                        .child(result_stat(
                            "NOTES HIT",
                            format!("{}/{}", summary.hits, summary.scored_total),
                            pal,
                            c(pal.success),
                        ))
                        .child(result_stat(
                            "SKIPPED",
                            summary.counts[Judge::Miss.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Miss)),
                        ))
                        .child(result_stat(
                            "WRONG KEYS",
                            summary.counts[Judge::Wrong.index()].to_string(),
                            pal,
                            c(judge_color(Judge::Wrong)),
                        ))
                        .child(result_stat(
                            "ACCURACY",
                            format!("{accuracy}%"),
                            pal,
                            c(pal.text),
                        ))
                        .child(result_stat(
                            "MAX COMBO",
                            format!("×{}", summary.max_combo),
                            pal,
                            c(pal.text),
                        )),
                );
                card = card.child(
                    div()
                        .text_xs()
                        .text_color(c(pal.text_muted))
                        .child(format!(
                            "{} · {}",
                            summary.hand.label(),
                            format!("Speed {:.2}×", summary.speed)
                        )),
                );
            }
            PlayMode::Watch => {
                card = card.child(
                    div()
                        .text_sm()
                        .text_color(c(pal.text_muted))
                        .child("Hope you enjoyed listening. Try Practice or Play a Song next!"),
                );
            }
        }

        card = card.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pt_2()
                .child(button(
                    "results-retry",
                    "Retry",
                    BtnKind::Secondary,
                    &pal,
                    cx.listener(|this, _, _, cx| this.restart_song(cx)),
                ))
                .child(button(
                    "results-back",
                    "Back to Library",
                    BtnKind::Ghost,
                    &pal,
                    cx.listener(|this, _, window, cx| this.back_to_library(window, cx)),
                ))
                .child(button(
                    "results-next",
                    "Next Song",
                    BtnKind::Primary,
                    &pal,
                    cx.listener(move |this, _, window, cx| {
                        this.open_song(next_idx, window, cx);
                    }),
                )),
        );

        backdrop(pal, card, 0.68)
    }

    // ------------------------------------------------------------------ settings

    fn render_settings_modal(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let tab = self.settings_tab;

        let tabs = [
            (SettingsTab::General, "General", "icons/gear.svg", "tab-general"),
            (SettingsTab::Display, "Display", "icons/display.svg", "tab-display"),
            (SettingsTab::Gameplay, "Gameplay", "icons/music.svg", "tab-gameplay"),
            (SettingsTab::Audio, "Audio & Input", "icons/volume.svg", "tab-audio"),
            (SettingsTab::Controls, "Controls", "icons/keyboard.svg", "tab-controls"),
        ];
        let mut tab_items = Vec::new();
        for (t, label, icon_path, id) in tabs {
            let selected = tab == t;
            tab_items.push(
                div()
                    .id(id)
                    .flex()
                    .items_center()
                    .gap_3()
                    .h(px(38.0))
                    .px_3()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if selected {
                        c(pal.text)
                    } else {
                        c(pal.text_muted)
                    })
                    .when(selected, |s| s.bg(c(pal.accent_soft)))
                    .hover(|s| s.bg(c(pal.panel_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_tab = t;
                        cx.notify();
                    }))
                    .child(icon(
                        icon_path,
                        16.0,
                        if selected {
                            c(pal.accent_hover)
                        } else {
                            c(pal.text_dim)
                        },
                    ))
                    .child(label)
                    .into_any_element(),
            );
        }

        let content = match tab {
            SettingsTab::General => self.render_settings_general(cx),
            SettingsTab::Display => self.render_settings_display(cx),
            SettingsTab::Gameplay => self.render_settings_gameplay(cx),
            SettingsTab::Audio => self.render_settings_audio(cx),
            SettingsTab::Controls => self.render_settings_controls(cx),
        };

        let card = div()
            .flex()
            .flex_col()
            .w(px(1080.0))
            .h(px(780.0))
            .max_w(relative(0.94))
            .max_h(relative(0.94))
            .rounded_xl()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border_strong))
            .shadow_xl()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_none()
                    .h(px(58.0))
                    .px_5()
                    .border_b_1()
                    .border_color(c(pal.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("icons/gear.svg", 18.0, c(pal.accent_hover)))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child("Settings"),
                            ),
                    )
                    .child(icon_button(
                        "settings-close",
                        "icons/close.svg",
                        34.0,
                        17.0,
                        false,
                        &pal,
                        cx.listener(|this, _, _, cx| {
                            this.show_settings = false;
                            this.keybind_capture = None;
                            this.confirm_reset = false;
                            this.persist_settings();
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .w(px(190.0))
                            .gap_1()
                            .p_4()
                            .border_r_1()
                            .border_color(c(pal.border))
                            .bg(c(pal.bg_deep))
                            .children(tab_items),
                    )
                    .child(
                        div()
                            .id("settings-content")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap_4()
                            .p_5()
                            .overflow_y_scroll()
                            .pb_4()
                            .child(content),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_none()
                    .h(px(54.0))
                    .px_5()
                    .border_t_1()
                    .border_color(c(pal.border))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_dim))
                            .child("Changes are saved automatically"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(pal.text_dim))
                                    .child("OpenKeySynth 0.1 · GPUI"),
                            )
                            .child(button(
                                "settings-done",
                                "Done",
                                BtnKind::Primary,
                                &pal,
                                cx.listener(|this, _, _, cx| {
                                    this.show_settings = false;
                                    this.keybind_capture = None;
                                    this.confirm_reset = false;
                                    this.persist_settings();
                                    cx.notify();
                                }),
                            )),
                    ),
            );

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(pal.overlay, 0.72))
            .occlude()
            .child(card)
            .into_any_element()
    }

    fn render_settings_general(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let current_theme = self.settings.theme.clone();
        let mut theme_btns = Vec::new();
        for (id, label) in THEMES {
            let selected = current_theme == id;
            theme_btns.push(
                div()
                    .id(SharedString::from(format!("theme-{id}")))
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(38.0))
                    .rounded_lg()
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(c(if selected { pal.accent } else { pal.panel_alt }))
                    .text_color(if selected {
                        c(0xffffff)
                    } else {
                        c(pal.text_muted)
                    })
                    .border_1()
                    .border_color(c(if selected { pal.accent } else { pal.border }))
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.theme = id.to_string();
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(if selected {
                        icon("icons/check.svg", 14.0, c(0xffffff))
                    } else {
                        icon("icons/target.svg", 14.0, c(pal.text_dim))
                    })
                    .child(label.to_string())
                    .into_any_element(),
            );
        }

        let reset_area = if self.confirm_reset {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(c(pal.error))
                        .child("Erase all scores and favorites?"),
                )
                .child(button(
                    "reset-yes",
                    "Yes, reset",
                    BtnKind::Danger,
                    &pal,
                    cx.listener(|this, _, _, cx| {
                        this.progress.clear();
                        let _ = crate::storage::save_progress(&this.progress);
                        this.confirm_reset = false;
                        this.push_toast("All progress reset", cx);
                    }),
                ))
                .child(button(
                    "reset-cancel",
                    "Cancel",
                    BtnKind::Ghost,
                    &pal,
                    cx.listener(|this, _, _, cx| {
                        this.confirm_reset = false;
                        cx.notify();
                    }),
                ))
        } else {
            div().child(button(
                "reset-progress",
                "Reset all progress",
                BtnKind::Danger,
                &pal,
                cx.listener(|this, _, _, cx| {
                    this.confirm_reset = true;
                    cx.notify();
                }),
            ))
        };

        let left = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(settings_heading("Appearance", "Pick the palette for the whole app.", &pal))
            .child(div().flex().gap_2().children(theme_btns))
            .child(settings_heading("Visual aids", "Tune what you see while playing.", &pal))
            .child(self.toggle_row(
                cx,
                "toggle-note-labels",
                ToggleField::NoteLabels,
                "Note names on falling notes",
                "Show note names (C4, D#4 …) inside falling note bars.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-key-labels",
                ToggleField::KeyLabels,
                "Labels on the keyboard",
                "Name piano keys on the keyboard, including black keys.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-keybinds",
                ToggleField::ShowKeybinds,
                "Keybind hints on keys & notes",
                "Show the bound computer key (Q, A, W…) on keys and falling notes.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-finger-hints",
                ToggleField::FingerHints,
                "Finger hints",
                "Show suggested finger numbers (1 = thumb … 5 = pinky).",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-practice-guide",
                ToggleField::PracticeHighlight,
                "Practice guidance",
                "Highlight the columns and keys the song is waiting for.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-countdown",
                ToggleField::Countdown,
                "Countdown before a song",
                "Show a 3-2-1 lead-in when playback starts.",
            ));

        let right = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(settings_heading(
                "Performance overlay",
                "Live diagnostics shown while you play.",
                &pal,
            ))
            .child(self.toggle_row(
                cx,
                "toggle-show-fps",
                ToggleField::ShowFps,
                "FPS counter",
                "Show the live render frame rate in the overlay.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-show-latency",
                ToggleField::ShowLatency,
                "Frame latency",
                "Show current render latency in milliseconds.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-show-memory",
                ToggleField::ShowMemory,
                "Memory usage",
                "Show the app's working-set memory in MB.",
            ))
            .child(self.toggle_row(
                cx,
                "toggle-show-gpu",
                ToggleField::ShowGpu,
                "GPU usage",
                "Show total GPU engine utilization (Windows).",
            ))
            .child(settings_heading("Progress", "Stored locally in your user profile.", &pal))
            .child(reset_area);

        div()
            .flex()
            .flex_row()
            .items_start()
            .gap_5()
            .child(left)
            .child(right)
            .into_any_element()
    }

    fn render_settings_display(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let mode = self.settings.window_mode;
        let selected_res = (
            self.settings.resolution_width,
            self.settings.resolution_height,
        );
        let current_label = self.display_info.current_label();

        let mut mode_chips = Vec::new();
        for candidate in [
            WindowMode::Windowed,
            WindowMode::FullscreenWindow,
            WindowMode::FullScreen,
        ] {
            let selected = mode == candidate;
            mode_chips.push(settings_chip(
                SharedString::from(format!("window-mode-{candidate:?}")),
                candidate.label(),
                selected,
                &pal,
                cx.listener(move |this, _, window, cx| {
                    this.set_window_mode(candidate, window, cx)
                }),
            ));
        }

        let mut resolutions: Vec<(u32, u32, String)> =
            vec![(0, 0, "Desktop".to_string())];
        for (w, h) in self.display_info.resolution_options() {
            resolutions.push((w, h, format!("{w} × {h}")));
        }
        if selected_res.0 > 0
            && selected_res.1 > 0
            && !resolutions
                .iter()
                .any(|(w, h, _)| (*w, *h) == selected_res)
        {
            resolutions.push((
                selected_res.0,
                selected_res.1,
                format!("{} × {}", selected_res.0, selected_res.1),
            ));
        }
        let mut res_chips = Vec::new();
        for (w, h, label) in resolutions {
            let selected = selected_res == (w, h);
            res_chips.push(settings_chip(
                SharedString::from(format!("resolution-{w}x{h}")),
                label,
                selected,
                &pal,
                cx.listener(move |this, _, window, cx| {
                    this.set_resolution(w, h, window, cx)
                }),
            ));
        }

        let rates = self.display_info.refresh_rates(selected_res.0, selected_res.1);
        let active_refresh = if self.settings.refresh_hz == 0
            || !rates.contains(&self.settings.refresh_hz)
        {
            0
        } else {
            self.settings.refresh_hz
        };
        let mut refresh_chips = vec![settings_chip(
            "refresh-auto",
            "Auto",
            active_refresh == 0,
            &pal,
            cx.listener(|this, _, window, cx| this.set_refresh_rate(0, window, cx)),
        )];
        if selected_res.0 > 0 && selected_res.1 > 0 {
            for hz in rates {
                refresh_chips.push(settings_chip(
                    SharedString::from(format!("refresh-{hz}")),
                    format!("{hz} Hz"),
                    active_refresh == hz,
                    &pal,
                    cx.listener(move |this, _, window, cx| {
                        this.set_refresh_rate(hz, window, cx)
                    }),
                ));
            }
        }

        let mut menu_fps_chips = Vec::new();
        let mut playing_fps_chips = Vec::new();
        for &fps in FPS_LIMIT_OPTIONS {
            let label = if fps == 0 {
                "Display".to_string()
            } else {
                fps.to_string()
            };
            menu_fps_chips.push(settings_chip(
                SharedString::from(format!("menu-fps-{fps}")),
                label.clone(),
                self.settings.menu_fps_limit == fps,
                &pal,
                cx.listener(move |this, _, _, cx| this.set_fps_limit(false, fps, cx)),
            ));
            playing_fps_chips.push(settings_chip(
                SharedString::from(format!("playing-fps-{fps}")),
                label,
                self.settings.playing_fps_limit == fps,
                &pal,
                cx.listener(move |this, _, _, cx| this.set_fps_limit(true, fps, cx)),
            ));
        }

        let res_hint = match mode {
            WindowMode::Windowed => {
                "Sets the window's client size. Desktop uses the default window size."
            }
            WindowMode::FullscreenWindow => {
                "Fullscreen Window follows your desktop resolution and refresh rate. Pick Windowed or Full Screen to apply a different mode."
            }
            WindowMode::FullScreen => {
                "Switches the monitor to this resolution while Full Screen is active; the original desktop mode is restored when you leave."
            }
        };
        let refresh_hint = if selected_res.0 > 0 && selected_res.1 > 0 {
            "Auto prefers the desktop refresh rate when that resolution supports it, otherwise the highest available rate."
        } else {
            "Desktop keeps the current display mode and refresh rate. Pick a resolution to enable refresh-rate selection."
        };

        let left = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(settings_heading(
                "Window",
                "Window mode, resolution and fullscreen display behavior.",
                &pal,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(field_label("WINDOW MODE", &pal))
                    .child(div().flex().flex_wrap().gap_2().children(mode_chips))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child(mode.description()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(field_label("RESOLUTION", &pal))
                    .child(div().flex().flex_wrap().gap_2().children(res_chips))
                    .child(div().text_xs().text_color(c(pal.text_muted)).child(res_hint)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(field_label("REFRESH RATE", &pal))
                    .child(div().flex().flex_wrap().gap_2().children(refresh_chips))
                    .child(div().text_xs().text_color(c(pal.text_muted)).child(refresh_hint)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(icon("icons/display.svg", 16.0, c(pal.accent_hover)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text_dim))
                                    .child("CURRENT MONITOR"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text))
                                    .child(current_label),
                            ),
                    ),
            );

        let right = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(settings_heading(
                "Frame rate limits",
                "Control render cadence in menus and during active songs.",
                &pal,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(field_label("MENUS & OVERLAYS", &pal))
                    .child(div().flex().flex_wrap().gap_2().children(menu_fps_chips))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child("Library, ready/pause/results screens and overlays. Display follows your monitor refresh; lower caps reduce GPU work."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(field_label("WHILE PLAYING", &pal))
                    .child(div().flex().flex_wrap().gap_2().children(playing_fps_chips))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child("Active songs in Watch, Practice and Performance. Display sync is smoothest; lower caps save power."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(ca(pal.accent_soft, 0.55))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.accent_hover))
                            .child("HOW IT WORKS"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child("Display synchronizes frames to your monitor. Choosing 30/60/90/120/144 caps continuous rendering at that rate; a cap higher than your monitor refresh is still limited by the display. Gameplay stays real-time using elapsed frame time."),
                    ),
            );

        div()
            .flex()
            .flex_row()
            .items_start()
            .gap_5()
            .child(left)
            .child(right)
            .into_any_element()
    }

    fn render_settings_gameplay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(settings_heading(
                "Note speed",
                "How long a falling note takes to cross the playfield.",
                &pal,
            ))
            .child(self.slider_row(cx, SliderId::FallTime, "Note fall time", "Shorter = faster notes"))
            .child(settings_heading("Metronome", "The metronome can also be toggled during play with M.", &pal))
            .child(self.toggle_row(
                cx,
                "toggle-metro-default",
                ToggleField::MetronomeDefault,
                "Metronome on by default",
                "Start each new song with the metronome enabled.",
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Difficulty levels"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child("1 Beginner · 2 Easy · 3 Intermediate · 4 Advanced · 5 Expert. Imported MIDI files are rated automatically from their note density."),
                    ),
            )
            .into_any_element()
    }

    fn render_settings_audio(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let audio_ok = self.audio.is_available();
        let audio_text = if audio_ok {
            format!(
                "{} · {} Hz",
                self.audio
                    .device_name
                    .clone()
                    .unwrap_or_else(|| "Default output".into()),
                self.audio.sample_rate
            )
        } else {
            self.audio
                .error
                .clone()
                .unwrap_or_else(|| "Audio output unavailable".into())
        };

        let mut device_rows = Vec::new();
        let none_active = self.midi.connected.is_none();
        device_rows.push(
            div()
                .id("midi-device-off")
                .flex()
                .items_center()
                .justify_between()
                .h(px(38.0))
                .px_3()
                .rounded_lg()
                .cursor_pointer()
                .bg(c(if none_active { pal.accent_soft } else { pal.panel_alt }))
                .border_1()
                .border_color(c(if none_active { pal.accent } else { pal.border }))
                .hover(|s| s.border_color(c(pal.accent_hover)))
                .on_click(cx.listener(|this, _, _, cx| this.set_midi_device(None, cx)))
                .child(div().text_sm().child("Off"))
                .when(none_active, |this| {
                    this.child(icon("icons/check.svg", 15.0, c(pal.accent_hover)))
                })
                .into_any_element(),
        );
        let ports = self.midi.ports().to_vec();
        for port in ports {
            let active = self.midi.connected.as_deref() == Some(port.as_str());
            let port_name = port.clone();
            device_rows.push(
                div()
                    .id(SharedString::from(format!("midi-device-{port}")))
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(38.0))
                    .px_3()
                    .rounded_lg()
                    .cursor_pointer()
                    .bg(c(if active { pal.accent_soft } else { pal.panel_alt }))
                    .border_1()
                    .border_color(c(if active { pal.accent } else { pal.border }))
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_midi_device(Some(port_name.clone()), cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("icons/keyboard.svg", 15.0, c(pal.text_muted)))
                            .child(div().text_sm().child(port)),
                    )
                    .when(active, |this| {
                        this.child(icon("icons/check.svg", 15.0, c(pal.accent_hover)))
                    })
                    .into_any_element(),
            );
        }
        if self.midi.ports().is_empty() {
            device_rows.push(
                div()
                    .text_xs()
                    .text_color(c(pal.text_muted))
                    .child("No MIDI input devices detected. Plug in a keyboard and press Refresh.")
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(settings_heading("Playback", "Volume and audio device.", &pal))
            .child(self.slider_row(cx, SliderId::Volume, "Master volume", "Overall synth loudness"))
            .child(self.slider_row(
                cx,
                SliderId::Metronome,
                "Metronome volume",
                "Click level relative to the piano",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(c(pal.panel_alt))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(div().size(px(8.0)).rounded_full().bg(c(if audio_ok { pal.success } else { pal.error })))
                    .child(div().text_xs().text_color(c(pal.text_muted)).child(format!("Output: {audio_text}"))),
            )
            .child(settings_heading("Computer keyboard", "Play with your typing keyboard.", &pal))
            .child(self.toggle_row(
                cx,
                "toggle-keyboard-input",
                ToggleField::KeyboardInput,
                "Computer keyboard plays notes",
                "Uses your configured key map and playable range from Controls (default: pt-PT 24-key layout).",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(settings_heading("MIDI input", "Connect a digital piano or MIDI controller.", &pal))
                    .child(button(
                        "midi-refresh",
                        "Refresh",
                        BtnKind::Secondary,
                        &pal,
                        cx.listener(|this, _, _, cx| this.refresh_midi_ports(cx)),
                    )),
            )
            .child(div().flex().flex_col().gap_2().children(device_rows))
            .into_any_element()
    }

    fn render_settings_controls(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let start = self.settings.range_start;
        let end = self.settings.range_end();
        let len = self.settings.keybinds.len();
        let jump_down = self.settings.pattern_jump_delta(-1).abs();
        let jump_up = self.settings.pattern_jump_delta(1);
        let capturing = self.keybind_capture;
        let prompt = match capturing {
            Some(idx) => {
                let pitch = (start as u16 + idx as u16).min(crate::model::HIGHEST_PITCH as u16) as u8;
                format!(
                    "Press the key you want for {} …  Esc cancels · Backspace unbinds",
                    note_name(pitch)
                )
            }
            None => "Click a piano key below, then press the computer key you want to bind to it."
                .to_string(),
        };

        let shortcuts: [(&str, &str); 14] = [
            ("Space", "Play / pause / start"),
            ("Ctrl+R", "Restart song"),
            ("Esc", "Back to library"),
            ("Enter", "Skip waiting note (Practice)"),
            ("↑ / ↓", "Speed up / slow down"),
            ("← / →", "Seek 5 seconds (Watch)"),
            ("Ctrl+← / →", "Move playable range 1 semitone"),
            ("Ctrl+Shift+← / →", "Jump playable range to next key pattern"),
            ("Ctrl+1", "Set loop start"),
            ("Ctrl+2", "Set loop end"),
            ("Ctrl+L", "Toggle loop"),
            ("Ctrl+M", "Toggle metronome"),
            ("Ctrl+H", "Cycle hands (Ready)"),
            ("Ctrl+E", "Cycle mode (Ready)"),
        ];
        let mut shortcut_rows = Vec::new();
        for (key, desc) in shortcuts {
            shortcut_rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .w(px(300.0))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .w(px(104.0))
                            .child(keycap(key, &pal)),
                    )
                    .child(div().text_xs().text_color(c(pal.text_muted)).child(desc))
                    .into_any_element(),
            );
        }

        let mut key_count_chips = Vec::new();
        for count in MIN_KEYS..=MAX_KEYS {
            let selected = count == len;
            key_count_chips.push(
                div()
                    .id(SharedString::from(format!("key-count-{count}")))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(27.0))
                    .h(px(27.0))
                    .rounded_md()
                    .border_1()
                    .border_color(c(if selected { pal.accent } else { pal.border }))
                    .bg(c(if selected { pal.accent } else { pal.panel_alt }))
                    .cursor_pointer()
                    .text_size(px(11.0))
                    .font_weight(if selected {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(if selected {
                        c(0xffffff)
                    } else {
                        c(pal.text_muted)
                    })
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_key_count(count, cx)))
                    .child(count.to_string()),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(settings_heading(
                "Playable range",
                "Your computer keyboard plays this span of piano keys (7–24 keys). Move it left or right to fit a song; keys outside it are shadowed.",
                &pal,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(range_button(
                        "range-set-down",
                        format!("−{jump_down}"),
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range_pattern(-1, cx)),
                    ))
                    .child(range_button(
                        "range-down",
                        "−1",
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range(-1, cx)),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .px_3()
                            .py_1()
                            .rounded_lg()
                            .bg(c(pal.panel_alt))
                            .border_1()
                            .border_color(c(pal.border))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{} – {}", note_name(start), note_name(end))),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(c(pal.text_dim))
                                    .child(format!("{len} keys")),
                            ),
                    )
                    .child(range_button(
                        "range-up",
                        "+1",
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range(1, cx)),
                    ))
                    .child(range_button(
                        "range-set-up",
                        format!("+{jump_up}"),
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range_pattern(1, cx)),
                    ))
                    .child(button(
                        "range-reset",
                        "Reset keys",
                        BtnKind::Ghost,
                        &pal,
                        cx.listener(|this, _, _, cx| this.reset_keymap(cx)),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_none()
                            .w(px(84.0))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.text_dim))
                            .child("WORKING KEYS"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(3.0))
                            .children(key_count_chips),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.accent_hover))
                                    .child("COMPUTER KEY MAP"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(if capturing.is_some() {
                                        pal.accent_hover
                                    } else {
                                        pal.text_muted
                                    }))
                                    .child(prompt),
                            ),
                    )
                    .child(self.render_keymap_editor(&pal, cx)),
            )
            .child(settings_heading("Player shortcuts", "Active on the player screen (not while searching).", &pal))
            .child(div().flex().flex_wrap().gap_2().children(shortcut_rows))
            .child(
                div()
                    .text_xs()
                    .text_color(c(pal.text_dim))
                    .child("MIDI keyboards are detected automatically and play all 88 keys; sustain (CC64) is supported."),
            )
            .into_any_element()
    }

    /// Interactive piano diagram of the playable range. Each key shows its computer
    /// keycap and note name; clicking a key starts keybinding capture for it.
    fn render_keymap_editor(&self, pal: &Palette, cx: &mut Context<Self>) -> AnyElement {
        const WHITE_W: f32 = 36.0;
        const BOARD_H: f32 = 86.0;
        const BLACK_W: f32 = 22.0;
        const BLACK_H: f32 = 46.0;
        let start = self.settings.range_start as u16;
        let len = self.settings.keybinds.len() as u16;
        let pitches: Vec<u8> = (start..start + len).map(|p| p as u8).collect();
        let whites: Vec<u8> = pitches.iter().copied().filter(|p| !is_black_key(*p)).collect();
        let blacks: Vec<u8> = pitches.iter().copied().filter(|p| is_black_key(*p)).collect();
        let total_w = whites.len().max(1) as f32 * WHITE_W;
        let capturing = self.keybind_capture;
        let mut board = div()
            .relative()
            .flex_none()
            .w(px(total_w))
            .h(px(BOARD_H));
        for (wi, &pitch) in whites.iter().enumerate() {
            let slot = (pitch as u16 - start) as usize;
            let binding = self.settings.keybinds.get(slot).cloned().unwrap_or_default();
            let is_cap = capturing == Some(slot);
            let is_empty = binding.is_empty();
            let is_c = pitch % 12 == 0;
            let label = if is_cap {
                "…".to_string()
            } else if binding.is_empty() {
                "—".to_string()
            } else {
                binding
            };
            board = board.child(
                div()
                    .id(SharedString::from(format!("keymap-white-{pitch}")))
                    .absolute()
                    .top_0()
                    .left(px(wi as f32 * WHITE_W))
                    .w(px(WHITE_W))
                    .h(px(BOARD_H))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(1.0))
                    .pb(px(4.0))
                    .rounded_b(px(6.0))
                    .rounded_t(px(2.0))
                    .border_1()
                    .border_color(c(if is_cap { pal.accent_hover } else { pal.border_strong }))
                    .bg(c(if is_cap { pal.accent_soft } else { pal.white_key }))
                    .cursor_pointer()
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.begin_keybind_capture(slot, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .min_w(px(20.0))
                            .h(px(18.0))
                            .px(px(3.0))
                            .rounded_md()
                            .bg(if is_cap {
                                c(pal.accent)
                            } else if is_empty {
                                ca(0x64748b, 0.4)
                            } else {
                                ca(0x0f172a, 0.82)
                            })
                            .text_size(px(10.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(0xf8fafc))
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(8.0))
                            .font_weight(if is_c { FontWeight::BOLD } else { FontWeight::NORMAL })
                            .text_color(c(0x64748b))
                            .child(note_name(pitch)),
                    ),
            );
        }
        for &pitch in &blacks {
            let slot = (pitch as u16 - start) as usize;
            let binding = self.settings.keybinds.get(slot).cloned().unwrap_or_default();
            let is_cap = capturing == Some(slot);
            let is_empty = binding.is_empty();
            let center = whites
                .iter()
                .position(|&w| w > pitch)
                .map(|idx| idx as f32 * WHITE_W)
                .unwrap_or(total_w);
            let left = (center - BLACK_W / 2.0).clamp(0.0, (total_w - BLACK_W).max(0.0));
            let label = if is_cap {
                "…".to_string()
            } else if binding.is_empty() {
                "—".to_string()
            } else {
                binding
            };
            board = board.child(
                div()
                    .id(SharedString::from(format!("keymap-black-{pitch}")))
                    .occlude()
                    .absolute()
                    .top_0()
                    .left(px(left))
                    .w(px(BLACK_W))
                    .h(px(BLACK_H))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(1.0))
                    .rounded_b(px(4.0))
                    .rounded_t(px(2.0))
                    .border_1()
                    .border_color(if is_cap { c(pal.accent_hover) } else { ca(0x000000, 0.6) })
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(c(pal.black_key_light), 0.0),
                        linear_color_stop(c(pal.black_key), 1.0),
                    ))
                    .cursor_pointer()
                    .hover(|s| s.border_color(c(pal.accent_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.begin_keybind_capture(slot, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .min_w(px(15.0))
                            .h(px(14.0))
                            .px(px(2.0))
                            .rounded(px(3.0))
                            .bg(if is_cap {
                                c(pal.accent)
                            } else if is_empty {
                                ca(0x64748b, 0.5)
                            } else {
                                ca(0xf8fafc, 0.92)
                            })
                            .text_size(px(9.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(if is_cap || is_empty {
                                c(0xffffff)
                            } else {
                                c(0x0f172a)
                            })
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(7.0))
                            .text_color(ca(0xf8fafc, 0.62))
                            .child(note_name(pitch)),
                    ),
            );
        }
        div()
            .flex()
            .justify_center()
            .p_3()
            .rounded_lg()
            .bg(c(pal.panel_alt))
            .border_1()
            .border_color(c(pal.border))
            .child(board)
            .into_any_element()
    }

    // ------------------------------------------------------------------ settings helpers

    fn toggle_row(
        &mut self,
        cx: &mut Context<Self>,
        id: &'static str,
        field: ToggleField,
        title: &'static str,
        subtitle: &'static str,
    ) -> AnyElement {
        let pal = self.palette;
        let checked = field.get(&self.settings);
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .p_3()
            .rounded_lg()
            .bg(c(pal.panel_alt))
            .border_1()
            .border_color(c(pal.border))
            .cursor_pointer()
            .hover(|s| s.border_color(c(pal.border_strong)))
            .on_click(cx.listener(move |this, _, _, cx| {
                let cur = field.get(&this.settings);
                field.set(&mut this.settings, !cur);
                this.persist_settings();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child(subtitle),
                    ),
            )
            .child(toggle_switch(checked, &pal))
            .into_any_element()
    }

    fn slider_row(
        &mut self,
        cx: &mut Context<Self>,
        id: SliderId,
        title: &'static str,
        hint: &'static str,
    ) -> AnyElement {
        const WIDTH: f32 = 280.0;
        let pal = self.palette;
        let value = self.slider_value(id);
        let (min, max) = Self::slider_range(id);
        let frac = ((value - min) / (max - min)).clamp(0.0, 1.0);
        let display = match id {
            SliderId::FallTime => format!("{value:.1} s"),
            _ => format!("{}%", (value * 100.0).round() as i32),
        };
        let el_id = match id {
            SliderId::FallTime => "slider-fall",
            SliderId::Volume => "slider-volume",
            SliderId::Metronome => "slider-metronome",
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded_lg()
            .bg(c(pal.panel_alt))
            .border_1()
            .border_color(c(pal.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(pal.text_muted))
                                    .child(hint),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.accent_hover))
                            .child(display),
                    ),
            )
            .child(
                div()
                    .id(el_id)
                    .relative()
                    .w(px(WIDTH))
                    .h(px(26.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.start_slider_drag(id, event, WIDTH, cx);
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                        this.drag_slider(event, cx);
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.end_slider_drag(cx);
                            cx.stop_propagation();
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.end_slider_drag(cx);
                        }),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(10.0))
                            .left_0()
                            .w_full()
                            .h(px(6.0))
                            .rounded_full()
                            .bg(c(pal.border_strong)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(10.0))
                            .left_0()
                            .h(px(6.0))
                            .w(relative(frac))
                            .rounded_full()
                            .bg(c(pal.accent)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(4.0))
                            .left(relative(frac))
                            .ml(px(-9.0))
                            .size(px(18.0))
                            .rounded_full()
                            .bg(c(pal.accent_hover))
                            .border_2()
                            .border_color(c(pal.panel)),
                    ),
            )
            .into_any_element()
    }
}

fn backdrop(pal: Palette, card: impl IntoElement, alpha: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(pal.overlay, alpha))
        .occlude()
        .child(card)
        .into_any_element()
}

fn settings_chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    pal: &Palette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px(px(12.0))
        .rounded_lg()
        .border_1()
        .border_color(c(if selected { pal.accent } else { pal.border }))
        .bg(c(if selected { pal.accent } else { pal.panel_alt }))
        .cursor_pointer()
        .text_size(px(12.0))
        .font_weight(if selected {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if selected {
            c(0xffffff)
        } else {
            c(pal.text_muted)
        })
        .hover(|s| s.border_color(c(pal.accent_hover)))
        .on_click(on_click)
        .child(label)
        .into_any_element()
}

fn field_label(label: &'static str, pal: &Palette) -> AnyElement {
    div()
        .text_size(px(9.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(pal.text_dim))
        .child(label)
        .into_any_element()
}

fn settings_heading(title: &str, subtitle: &str, pal: &Palette) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .mt_1()
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.accent_hover))
                .child(title.to_uppercase()),
        )
        .child(
            div()
                .text_xs()
                .text_color(c(pal.text_muted))
                .child(subtitle.to_string()),
        )
        .into_any_element()
}

fn pause_stat(label: &'static str, value: String, pal: Palette) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(9.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.text_dim))
                .child(label),
        )
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.text))
                .child(value),
        )
        .into_any_element()
}

fn result_stat(label: &'static str, value: String, pal: Palette, color: gpui::Rgba) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .w(px(110.0))
        .py_2()
        .rounded_lg()
        .bg(c(pal.panel_alt))
        .border_1()
        .border_color(c(pal.border))
        .child(
            div()
                .text_size(px(9.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.text_dim))
                .child(label),
        )
        .child(
            div()
                .text_size(px(17.0))
                .font_weight(FontWeight::BOLD)
                .text_color(color)
                .child(value),
        )
        .into_any_element()
}

fn mini_toggle(
    id: &'static str,
    label: &'static str,
    on: bool,
    pal: Palette,
    cx: &mut Context<SynthApp>,
    toggle: impl Fn(&mut SynthApp) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(px(34.0))
        .px_3()
        .rounded_lg()
        .border_1()
        .border_color(c(if on { pal.accent } else { pal.border }))
        .bg(c(if on { pal.accent_soft } else { pal.panel_alt }))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if on { c(pal.text) } else { c(pal.text_muted) })
        .hover(|s| s.border_color(c(pal.accent_hover)))
        .on_click(cx.listener(move |this, _, _, cx| {
            toggle(this);
            this.persist_settings();
            cx.notify();
        }))
        .child(icon(
            "icons/check.svg",
            12.0,
            if on { c(pal.accent_hover) } else { c(pal.text_dim) },
        ))
        .child(label)
        .into_any_element()
}


