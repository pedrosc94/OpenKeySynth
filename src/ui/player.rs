//! Player screen: falling-note playfield, 88-key keyboard and transport bar.

use crate::app::{SettingsTab, SynthApp};
use crate::game::{format_time, Judge, Phase, PlayMode, STATUS_HIT, STATUS_PENDING};
use crate::model::{note_letter, note_name, Hand, HandFilter};
use crate::theme::{Palette, c, ca, judge_color, shade_hex};
use crate::ui::{hand_dot, icon, icon_button, range_button};
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, ElementId, FontWeight, MouseButton, MouseDownEvent, Window, div,
    linear_color_stop, linear_gradient, px, relative,
};

pub const TOP_BAR_H: f32 = 58.0;
pub const TIMELINE_H: f32 = 46.0;
pub const KEYBOARD_H: f32 = 168.0;

impl SynthApp {
    pub fn render_player(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let size = window.viewport_size();
        let vw = f32::from(size.width);
        let vh = f32::from(size.height);
        let play_h = (vh - TOP_BAR_H - TIMELINE_H - KEYBOARD_H).max(160.0);
        let scale = vw / 52.0;

        let top = self.render_player_top_bar(cx);
        let timeline = self.render_timeline(cx);
        let stage = self.render_stage(play_h, scale, cx);

        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(top)
            .child(timeline)
            .child(stage)
            .into_any_element()
    }

    fn render_player_top_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let phase = self.phase;
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song = &self.songs[player.song_idx];
        let title = song.title.clone();
        let composer = song.composer.clone();
        let diff_label = format!("Lv {} · {}", song.difficulty, song.difficulty_label());
        let mode = if phase == Phase::Ready {
            self.ready_mode
        } else {
            player.mode
        };
        let hand = if phase == Phase::Ready {
            self.ready_hand
        } else {
            player.hand
        };
        let score = player.earned;
        let combo = player.combo;
        let accuracy = (player.accuracy() * 100.0).round() as i32;
        let hits = player.hits;
        let total = player.scored_total;

        let play_icon = match phase {
            Phase::Playing => "icons/pause.svg",
            Phase::Finished => "icons/restart.svg",
            _ => "icons/play.svg",
        };

        let mut stats = div().flex().items_center().gap_5().mr_3();
        if phase != Phase::Ready {
            match mode {
                PlayMode::Performance => {
                    stats = stats
                        .child(stat_block("SCORE", score.to_string(), pal, c(pal.text)))
                        .child(stat_block(
                            "COMBO",
                            format!("×{combo}"),
                            pal,
                            if combo >= 10 { c(pal.gold) } else { c(pal.text) },
                        ))
                        .child(stat_block("ACCURACY", format!("{accuracy}%"), pal, c(pal.text)));
                }
                PlayMode::Practice => {
                    stats = stats
                        .child(stat_block("NOTES", format!("{hits}/{total}"), pal, c(pal.text)))
                        .child(stat_block(
                            "ACCURACY",
                            format!("{accuracy}%"),
                            pal,
                            c(pal.text),
                        ));
                }
                PlayMode::Watch => {}
            }
        }

        div()
            .flex()
            .items_center()
            .flex_none()
            .gap_3()
            .h(px(TOP_BAR_H))
            .px_5()
            .bg(c(pal.panel))
            .border_b_1()
            .border_color(c(pal.border))
            .child(icon_button(
                "player-back",
                "icons/back.svg",
                36.0,
                18.0,
                false,
                &pal,
                cx.listener(|this, _, window, cx| this.back_to_library(window, cx)),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .min_w_0()
                    .max_w(px(420.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD)
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child(div().truncate().child(composer))
                            .child(div().text_color(c(pal.text_dim)).child("·"))
                            .child(div().flex_none().child(diff_label)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .h(px(30.0))
                    .px_3()
                    .ml_2()
                    .rounded_full()
                    .bg(c(pal.accent_soft))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(pal.accent_hover))
                    .child(icon("icons/target.svg", 13.0, c(pal.accent_hover)))
                    .child(format!("{} · {}", mode.short_label(), hand.label())),
            )
            .when(hand != HandFilter::Both, |this| {
                let other = match hand {
                    HandFilter::Left => Hand::Right,
                    HandFilter::Right => Hand::Left,
                    HandFilter::Both => Hand::Left,
                };
                this.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .h(px(30.0))
                        .px_3()
                        .rounded_full()
                        .bg(c(pal.panel_alt))
                        .border_1()
                        .border_color(c(pal.border))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(pal.text_muted))
                        .child(hand_dot(other, 7.0, &pal))
                        .child(format!("{} auto-plays", other.label())),
                )
            })
            .child(div().flex_1())
            .child(stats)
            .child(
                div()
                    .id("transport-play")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(40.0))
                    .rounded_full()
                    .bg(c(pal.accent))
                    .cursor_pointer()
                    .hover(|s| s.bg(c(pal.accent_hover)))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_play_pause(cx)))
                    .child(icon(play_icon, 18.0, c(0xffffff))),
            )
            .when(phase != Phase::Ready, |this| {
                this.child(icon_button(
                    "player-restart",
                    "icons/restart.svg",
                    36.0,
                    17.0,
                    false,
                    &pal,
                    cx.listener(|this, _, _, cx| this.restart_song(cx)),
                ))
            })
            .child(icon_button(
                "player-settings",
                "icons/gear.svg",
                36.0,
                18.0,
                false,
                &pal,
                cx.listener(|this, _, _, cx| this.open_settings(SettingsTab::General, cx)),
            ))
            .into_any_element()
    }

    fn render_timeline(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let phase = self.phase;
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song = &self.songs[player.song_idx];
        let duration = song.duration.max(0.1);
        let pos = player.position.max(0.0);
        let frac = (pos / duration).clamp(0.0, 1.0);
        let loop_region = if player.mode != PlayMode::Performance {
            match (player.loop_a, player.loop_b) {
                (Some(a), Some(b)) if b > a + 0.2 => Some((a, b)),
                _ => None,
            }
        } else {
            None
        };
        let loop_on = player.loop_on;
        let speed = player.speed;
        let practice_blocked = player.mode == PlayMode::Practice && player.practice_blocked;
        let mode = player.mode;
        let mutey = self.metronome_on;
        let finished_stars = player.stars();
        let range_start = self.settings.range_start;
        let range_label = format!(
            "{} – {}",
            note_name(range_start),
            note_name(self.settings.range_end())
        );
        let range_len = self.settings.keybinds.len();
        let jump_down = self.settings.pattern_jump_delta(-1).abs();
        let jump_up = self.settings.pattern_jump_delta(1);

        let fill_color = if phase == Phase::Finished && finished_stars >= 3 {
            pal.gold
        } else {
            pal.accent
        };

        let track = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(26.0))
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(6.0))
                    .rounded_full()
                    .bg(c(pal.border))
                    .when_some(loop_region, |this, (a, b)| {
                        this.child(
                            div()
                                .absolute()
                                .top_0()
                                .left(relative((a / duration).clamp(0.0, 1.0)))
                                .w(relative(((b - a) / duration).clamp(0.0, 1.0)))
                                .h_full()
                                .rounded_full()
                                .bg(ca(pal.warning, if loop_on { 0.5 } else { 0.22 })),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(relative(frac))
                            .rounded_full()
                            .bg(c(fill_color)),
                    )
                    .when_some(loop_region, |this, (a, b)| {
                        this.child(
                            div()
                                .absolute()
                                .top(px(-3.0))
                                .left(relative((a / duration).clamp(0.0, 1.0)))
                                .ml(px(-1.0))
                                .w(px(2.0))
                                .h(px(12.0))
                                .rounded_full()
                                .bg(c(if loop_on { pal.warning } else { pal.text_dim })),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(-3.0))
                                .left(relative((b / duration).clamp(0.0, 1.0)))
                                .ml(px(-1.0))
                                .w(px(2.0))
                                .h(px(12.0))
                                .rounded_full()
                                .bg(c(if loop_on { pal.warning } else { pal.text_dim })),
                        )
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top(px(7.0))
                    .left(relative(frac))
                    .ml(px(-6.0))
                    .size(px(12.0))
                    .rounded_full()
                    .bg(c(fill_color))
                    .border_2()
                    .border_color(c(pal.bg)),
            );

        div()
            .flex()
            .items_center()
            .flex_none()
            .gap_3()
            .h(px(TIMELINE_H))
            .px_5()
            .bg(c(pal.bg))
            .border_b_1()
            .border_color(c(pal.border))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(44.0))
                    .justify_end()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(pal.text_muted))
                    .child(format_time(pos)),
            )
            .child(track)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(44.0))
                    .text_sm()
                    .text_color(c(pal.text_dim))
                    .child(format_time(duration)),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .child(icon("icons/keyboard.svg", 15.0, c(pal.text_dim)))
                    .child(range_button(
                        "player-range-set-down",
                        format!("−{jump_down}"),
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range_pattern(-1, cx)),
                    ))
                    .child(range_button(
                        "player-range-down",
                        "−1",
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range(-1, cx)),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .h(px(30.0))
                            .px_2()
                            .rounded_lg()
                            .bg(c(pal.panel_alt))
                            .border_1()
                            .border_color(c(pal.border))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(pal.text))
                                    .child(range_label),
                            )
                            .child(
                                div()
                                    .text_size(px(8.5))
                                    .text_color(c(pal.text_dim))
                                    .child(format!("{range_len} keys")),
                            ),
                    )
                    .child(range_button(
                        "player-range-up",
                        "+1",
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range(1, cx)),
                    ))
                    .child(range_button(
                        "player-range-set-up",
                        format!("+{jump_up}"),
                        &pal,
                        cx.listener(|this, _, _, cx| this.shift_key_range_pattern(1, cx)),
                    )),
            )
            .when(practice_blocked, |this| {
                this.child(
                    div()
                        .id("timeline-skip")
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .h(px(30.0))
                        .px_3()
                        .rounded_lg()
                        .bg(ca(pal.warning, 0.18))
                        .border_1()
                        .border_color(ca(pal.warning, 0.6))
                        .cursor_pointer()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(pal.warning))
                        .hover(|s| s.bg(ca(pal.warning, 0.28)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(player) = this.player.as_mut() {
                                let idx = player.song_idx;
                                let song = &this.songs[idx];
                                if player.skip_practice(song) {
                                    this.push_toast("Skipped note", cx);
                                }
                            }
                        }))
                        .child(icon("icons/skip.svg", 13.0, c(pal.warning)))
                        .child("Skip"),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_0()
                    .child(icon_button(
                        "speed-down",
                        "icons/minus.svg",
                        28.0,
                        14.0,
                        false,
                        &pal,
                        cx.listener(|this, _, _, cx| this.adjust_speed(-0.1, cx)),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(46.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.text))
                            .child(format!("{speed:.2}×")),
                    )
                    .child(icon_button(
                        "speed-up",
                        "icons/plus.svg",
                        28.0,
                        14.0,
                        false,
                        &pal,
                        cx.listener(|this, _, _, cx| this.adjust_speed(0.1, cx)),
                    )),
            )
            .child(icon_button(
                "timeline-metronome",
                "icons/metronome.svg",
                32.0,
                16.0,
                mutey,
                &pal,
                cx.listener(|this, _, _, cx| {
                    this.metronome_on = !this.metronome_on;
                    let msg = if this.metronome_on {
                        "Metronome on"
                    } else {
                        "Metronome off"
                    };
                    this.push_toast(msg, cx);
                }),
            ))
            .when(mode != PlayMode::Performance, |this| {
                this.child(icon_button(
                    "timeline-loop",
                    "icons/loop.svg",
                    32.0,
                    16.0,
                    loop_on,
                    &pal,
                    cx.listener(|this, _, _, cx| {
                        if this.phase == Phase::Ready || this.phase == Phase::Finished {
                            this.push_toast(
                                "Start the song, then press 1 for loop start and 2 for loop end",
                                cx,
                            );
                            return;
                        }
                        let result = this.player.as_mut().and_then(|p| p.toggle_loop());
                        match result {
                            Some(true) => this.push_toast("Loop enabled", cx),
                            Some(false) => this.push_toast("Loop disabled", cx),
                            None => this.push_toast(
                                "Set loop start with Ctrl+1 and loop end with Ctrl+2 first",
                                cx,
                            ),
                        }
                    }),
                ))
            })
            .into_any_element()
    }

    fn render_stage(&mut self, play_h: f32, scale: f32, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let keys = &self.keys;
        let settings = &self.settings;
        let Some(player) = self.player.as_ref() else {
            return div().into_any_element();
        };
        let song = &self.songs[player.song_idx];
        let pos = player.position;
        let mode = player.mode;
        let phase = self.phase;
        let fall_secs = settings.note_fall_secs.max(0.5);
        let pps = play_h / fall_secs;
        let total_w = 52.0 * scale;

        // ----- Playfield -----
        let mut playfield = div()
            .relative()
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(linear_gradient(
                180.,
                linear_color_stop(c(pal.playfield_top), 0.),
                linear_color_stop(c(pal.playfield_bottom), 1.),
            ));

        // VFX is anchored to the hit line and pressed keys rather than a floating
        // background wash, so the stage stays clean between notes.

        // Subtle black-key lane shading ties falling notes to the piano below.
        let lane_color = if pal.is_light { 0x0f172a } else { 0x000000 };
        let lane_alpha = if pal.is_light { 0.045 } else { 0.16 };
        for g in keys.iter().filter(|g| g.black) {
            playfield = playfield.child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(g.x_units * scale))
                    .w(px((g.width_units * scale).max(2.0)))
                    .h(px(play_h))
                    .bg(ca(lane_color, lane_alpha)),
            );
        }

        // Octave guides aligned with C keys.
        for g in keys.iter().filter(|g| g.pitch % 12 == 0) {
            playfield = playfield.child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(g.x_units * scale))
                    .w(px(1.0))
                    .h(px(play_h))
                    .bg(ca(pal.border_strong, 0.35)),
            );
        }

        // Pending practice notes (the ones the song is waiting for).
        let due_pitches: Vec<u8> =
            if mode == PlayMode::Practice && player.practice_blocked && phase == Phase::Playing {
                song.notes
                    .iter()
                    .enumerate()
                    .filter(|(i, n)| {
                        player.status[*i] == STATUS_PENDING
                            && player.note_is_user_played(n)
                            && (n.start - pos).abs() < 0.05
                    })
                    .map(|(_, n)| n.pitch)
                    .collect()
            } else {
                Vec::new()
            };

        if settings.practice_highlight && !due_pitches.is_empty() {
            for &pitch in &due_pitches {
                let g = &keys[(pitch.clamp(21, 108) - 21) as usize];
                let col_x = g.x_units * scale;
                let col_w = g.width_units * scale;
                playfield = playfield
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(col_x))
                            .w(px(col_w.max(4.0)))
                            .h(px(play_h))
                            .bg(linear_gradient(
                                0.,
                                linear_color_stop(ca(pal.success, 0.04), 0.0),
                                linear_color_stop(ca(pal.success, 0.26), 1.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(0.0))
                            .left(px(col_x))
                            .w(px(col_w.max(4.0)))
                            .h(px(4.0))
                            .bg(c(pal.success)),
                    );
            }
        }

        // Falling notes.
        let window_end = pos + fall_secs + 0.05;
        let lo = song.notes.partition_point(|n| n.start < pos - 24.0);
        let mut note_elements: Vec<AnyElement> = Vec::new();
        for (i, note) in song.notes.iter().enumerate().skip(lo) {
            if note.start > window_end {
                break;
            }
            let dur_px = (note.duration * pps).max(5.0);
            let bottom_y = play_h - (note.start - pos) * pps;
            let top_y = bottom_y - dur_px;
            if bottom_y < -2.0 || top_y > play_h {
                continue;
            }
            let g = &keys[(note.pitch.clamp(21, 108) - 21) as usize];
            let col_x = g.x_units * scale;
            let col_w = g.width_units * scale;
            let w = if g.black {
                col_w * 0.94
            } else {
                col_w * 0.86
            };
            let x = col_x + (col_w - w) / 2.0;
            let hand = note.hand;
            // Notes above black keys use a darker shade of the hand color.
            let (base, bright) = pal.note_colors(hand, g.black);
            // Background/auto-played note: excluded hand, or outside the playable
            // computer-keyboard range. Dimmed in Watch when focusing one hand.
            let background = player.note_is_background(note);
            let hit = player.status[i] == STATUS_HIT;
            let mut alpha: f32 = if background { 0.46 } else { 0.98 };
            if hit {
                alpha *= 0.42;
            }
            let is_due = due_pitches.contains(&note.pitch);

            let mut el = div()
                .absolute()
                .left(px(x))
                .top(px(top_y))
                .w(px(w))
                .h(px(dur_px))
                .overflow_hidden()
                .rounded_md()
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(ca(bright, alpha * 0.96), 0.0),
                    linear_color_stop(ca(base, alpha), 1.0),
                ))
                .border_1()
                .border_color(ca(bright, (alpha * 0.85).min(1.0)));
            if is_due {
                el = el
                    .border_2()
                    .border_color(c(0xffffff))
            }
            if !hit {
                el = el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(ca(0xffffff, if background { 0.10 } else { 0.26 })),
                );
            }

            let show_name = !hit && settings.note_labels && dur_px >= 15.0 && w >= 10.0;
            let binding = if !hit
                && settings.show_keybinds
                && settings.keyboard_input
                && dur_px >= 15.0
                && w >= 10.0
            {
                settings.keybind_for_pitch(note.pitch)
            } else {
                None
            };
            let show_bind = binding.is_some();
            let stack = show_name && show_bind && dur_px >= 36.0;
            let finger = if !hit && settings.finger_hints {
                note.finger
            } else {
                None
            };
            let show_finger = finger.is_some()
                && w >= 13.0
                && if stack {
                    dur_px >= 54.0
                } else {
                    show_name && dur_px >= 30.0
                };
            let narrow = w < 17.0;
            let dim_text = background;
            let name_text = if narrow {
                note_letter(note.pitch).to_string()
            } else {
                note_name(note.pitch)
            };

            if stack {
                if show_name {
                    el = el.child(
                        div()
                            .absolute()
                            .top(px(if show_finger { 16.0 } else { 3.0 }))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(falling_note_label(&name_text, dim_text, narrow)),
                    );
                }
                if let Some(binding) = binding {
                    el = el.child(
                        div()
                            .absolute()
                            .bottom(px(3.0))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(falling_keycap(binding, dim_text)),
                    );
                }
            } else if let Some(binding) = binding {
                el = el.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(show_finger, |this| this.pt(px(12.0)))
                        .child(falling_keycap(binding, dim_text)),
                );
            } else if show_name {
                el = el.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(show_finger, |this| this.pt(px(12.0)))
                        .child(falling_note_label(&name_text, dim_text, narrow)),
                );
            }
            if show_finger
                && let Some(f) = finger
            {
                el = el.child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .left(px(2.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(13.0))
                        .rounded_full()
                        .bg(ca(0x08111f, if dim_text { 0.42 } else { 0.72 }))
                        .border_1()
                        .border_color(ca(bright, if dim_text { 0.25 } else { 0.55 }))
                        .text_size(px(8.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(ca(0xf8fafc, if dim_text { 0.65 } else { 0.98 }))
                        .child(f.to_string()),
                );
            }
            note_elements.push(el.into_any_element());
        }
        playfield = playfield.children(note_elements);

        // Hit line + glow + hit pulse + wrong flash.
        let hit_flash = player
            .feedback
            .iter()
            .filter(|fb| matches!(fb.judge, Judge::Perfect | Judge::Good | Judge::Ok))
            .map(|fb| (1.0 - fb.age / 0.24).clamp(0.0, 1.0))
            .fold(0.0f32, f32::max);
        playfield = playfield
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(34.0 + hit_flash * 22.0))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(ca(pal.accent, 0.02), 0.0),
                        linear_color_stop(ca(pal.accent, 0.20 + hit_flash * 0.32), 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(3.0 + hit_flash * 2.0))
                    .bg(ca(pal.accent_hover, (0.90 + hit_flash * 0.10).min(1.0))),
            );
        for fb in &player.feedback {
            if !matches!(fb.judge, Judge::Perfect | Judge::Good | Judge::Ok) || fb.age >= 0.24 {
                continue;
            }
            let fade = (1.0 - fb.age / 0.24).clamp(0.0, 1.0);
            let g = &keys[(fb.pitch.clamp(21, 108) - 21) as usize];
            let col_x = g.x_units * scale;
            let col_w = g.width_units * scale;
            playfield = playfield.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(col_x))
                    .w(px(col_w.max(4.0)))
                    .h(px(8.0))
                    .bg(ca(judge_color(fb.judge), 0.78 * fade)),
            );
        }
        // Impact VFX on the hit line: lane beam, shockwave ring, core flash and sparks.
        for fb in &player.feedback {
            if !matches!(fb.judge, Judge::Perfect | Judge::Good | Judge::Ok) || fb.age >= 0.5 {
                continue;
            }
            let g = &keys[(fb.pitch.clamp(21, 108) - 21) as usize];
            let col_x = g.x_units * scale;
            let col_w = g.width_units * scale;
            let center_x = col_x + col_w / 2.0;
            let progress = (fb.age / 0.5).clamp(0.0, 1.0);
            let alpha = (1.0 - progress).powf(1.5);
            let color = judge_color(fb.judge);
            let beam_h = 48.0 + 112.0 * (1.0 - progress);
            playfield = playfield.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px((col_x - col_w * 0.28).max(0.0)))
                    .w(px((col_w * 1.56).max(10.0)))
                    .h(px(beam_h))
                    .bg(linear_gradient(
                        0.,
                        linear_color_stop(ca(color, alpha * 0.62), 0.0),
                        linear_color_stop(ca(color, 0.0), 1.0),
                    )),
            );
            let ring = 28.0 + progress * 124.0;
            let ring_h = ring * 0.46;
            playfield = playfield.child(
                div()
                    .absolute()
                    .left(px(center_x - ring * 0.5))
                    .top(px(play_h - ring_h * 0.55))
                    .w(px(ring))
                    .h(px(ring_h))
                    .rounded_full()
                    .border_2()
                    .border_color(ca(color, alpha * if matches!(fb.judge, Judge::Perfect) { 0.8 } else { 0.5 })),
            );
            let core = 10.0 + alpha * 26.0;
            playfield = playfield.child(
                div()
                    .absolute()
                    .left(px(center_x - core * 0.5))
                    .top(px(play_h - core * 0.32))
                    .w(px(core))
                    .h(px(core * 0.64))
                    .rounded_full()
                    .bg(ca(color, alpha * 0.55)),
            );
            for spark in 0..12 {
                let angle = spark as f32 * std::f32::consts::TAU / 12.0
                    + fb.pitch as f32 * 0.37;
                let radius = 14.0 + progress * 96.0;
                let sx = center_x + angle.cos() * radius;
                let sy = play_h - 4.0 + angle.sin() * radius * 0.46;
                let size = 5.4 - progress * 3.4;
                playfield = playfield.child(
                    div()
                        .absolute()
                        .left(px(sx - size * 0.5))
                        .top(px(sy - size * 0.5))
                        .size(px(size.max(1.2)))
                        .rounded_full()
                        .bg(ca(color, alpha)),
                );
            }
        }
        if player.wrong_flash > 0.0 {
            let a = (player.wrong_flash / 0.3).clamp(0.0, 1.0);
            playfield = playfield.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(5.0))
                    .bg(ca(pal.error, a)),
            );
        }

        // Floating judgment labels.
        for fb in &player.feedback {
            let alpha = (1.0 - fb.age / 0.9).clamp(0.0, 1.0);
            let g = &keys[(fb.pitch.clamp(21, 108) - 21) as usize];
            let center_x = (g.x_units + g.width_units / 2.0) * scale;
            let y = (play_h - 78.0 - fb.age * 48.0).max(4.0);
            let x = (center_x - 46.0).clamp(4.0, (total_w - 96.0).max(4.0));
            let color = judge_color(fb.judge);
            playfield = playfield.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(92.0))
                    .flex()
                    .justify_center()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ca(color, alpha))
                    .child(fb.judge.label()),
            );
        }

        // Countdown before playback starts.
        if phase == Phase::Playing && pos < 0.0 && settings.countdown {
            let count = (-pos).ceil().clamp(1.0, 3.0) as i32;
            playfield = playfield.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .child(
                        div()
                            .size(px(140.0))
                            .rounded_full()
                            .border_2()
                            .border_color(ca(pal.accent, 0.45))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_size(px(78.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(ca(pal.accent_hover, 0.95))
                                    .child(count.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(pal.text_muted))
                            .child("Get ready"),
                    ),
            );
        }

        // ----- Keyboard -----
        let kb_h = KEYBOARD_H;
        let black_h = kb_h * 0.62;
        let mut white_els: Vec<AnyElement> = Vec::new();
        let mut black_els: Vec<AnyElement> = Vec::new();
        let show_labels = settings.key_labels && scale >= 19.0;
        let show_keybinds = settings.show_keybinds && settings.keyboard_input && scale >= 19.0;
        // Colors for piano keys outside the computer-keyboard playable range.
        let (shade_white_top, shade_white_bottom, shade_white_border, shade_white_text) =
            if pal.is_light {
                (0xd5dae3, 0xbcc4d1, 0xa9b2c0, 0x6b778b)
            } else {
                (0x4b525e, 0x393f4a, 0x2a2f38, 0x7b8595)
            };
        let (shade_black_top, shade_black_bottom, shade_black_text) = if pal.is_light {
            (0x97a0ae, 0x7f8896, 0x525b69)
        } else {
            (0x262b33, 0x181c22, 0x646e7d)
        };

        for g in keys.iter() {
            let pitch = g.pitch;
            let x = g.x_units * scale;
            let col_w = g.width_units * scale;
            let pressed = self.held_keys.contains_key(&pitch);
            let due = due_pitches.contains(&pitch);
            let flash = self.key_flashes.get(&pitch).and_then(|started| {
                let age = self.now.duration_since(*started).as_secs_f32();
                if age < 0.24 {
                    Some(1.0 - age / 0.24)
                } else {
                    None
                }
            });
            let auto_flash = self.auto_flashes.get(&pitch).and_then(|(started, hand)| {
                let age = self.now.duration_since(*started).as_secs_f32();
                if age < 0.32 {
                    Some((1.0 - age / 0.32, *hand))
                } else {
                    None
                }
            });
            let wrong_flash = self.wrong_key_flashes.get(&pitch).and_then(|started| {
                let age = self.now.duration_since(*started).as_secs_f32();
                if age < 0.32 {
                    Some(1.0 - age / 0.32)
                } else {
                    None
                }
            });
            let binding = if show_keybinds {
                settings.keybind_for_pitch(pitch)
            } else {
                None
            };
            let playable =
                !settings.keyboard_input || settings.keybind_for_pitch(pitch).is_some();
            let is_c = pitch % 12 == 0;

            if !g.black {
                let (top_col, bot_col, border_col) = if wrong_flash.is_some() {
                    (pal.error, shade_hex(pal.error, 0.62), pal.error)
                } else if pressed {
                    (pal.accent_hover, pal.accent, pal.accent_hover)
                } else if due {
                    (pal.success, pal.right_hand, pal.success)
                } else if !playable {
                    (shade_white_top, shade_white_bottom, shade_white_border)
                } else {
                    (pal.white_key, pal.white_key_shade, pal.border_strong)
                };
                let press_drop = if pressed { 2.0 } else { 0.0 };
                let mut key = div()
                    .id(ElementId::named_usize("wkey", pitch as usize))
                    .absolute()
                    .top(px(press_drop))
                    .left(px(x + 0.5))
                    .w(px((col_w - 1.0).max(2.0)))
                    .h(px(kb_h - press_drop))
                    .rounded_b(px(5.0))
                    .border_1()
                    .border_color(c(border_col))
                    .cursor_pointer()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(c(top_col), 0.0),
                        linear_color_stop(c(bot_col), 1.0),
                    ))
                    .when(playable, |el| el.hover(|s| s.border_color(c(pal.accent))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                            this.mouse_press_key(pitch, window, cx);
                        }),
                    );
                if wrong_flash.is_some()
                    || pressed
                    || due
                    || flash.is_some()
                    || auto_flash.is_some()
                {
                    let (glow, ga) = if let Some(amount) = wrong_flash {
                        (pal.error, 0.95 * amount)
                    } else if pressed {
                        (pal.accent_hover, 0.85)
                    } else if due {
                        (pal.success, 0.7)
                    } else if let Some((amount, hand)) = auto_flash {
                        (pal.hand_bright(hand), 0.85 * amount)
                    } else {
                        (pal.accent_hover, 0.5 * flash.unwrap_or(0.0))
                    };
                    key = key
                        .shadow(vec![gpui::BoxShadow::new(
                            px(0.0),
                            px(0.0),
                            ca(glow, ga * 0.9).into(),
                        )
                        .blur_radius(px(18.0))
                        .spread_radius(px(1.0))])
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(px(34.0))
                                .rounded_t(px(4.0))
                                .bg(linear_gradient(
                                    180.,
                                    linear_color_stop(ca(glow, ga), 0.0),
                                    linear_color_stop(ca(glow, 0.0), 1.0),
                                )),
                        );
                }
                let has_note_label = show_labels && col_w >= 17.0;
                if has_note_label {
                    let full_name = is_c || col_w >= 30.0;
                    let text = if full_name {
                        note_name(pitch)
                    } else {
                        note_letter(pitch).to_string()
                    };
                    key = key.child(
                        div()
                            .absolute()
                            .bottom(px(5.0))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .text_size(px(if full_name { 9.5 } else { 8.5 }))
                            .font_weight(if is_c {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if wrong_flash.is_some() || pressed || due {
                                ca(0xffffff, 0.95)
                            } else if !playable {
                                ca(shade_white_text, 0.75)
                            } else {
                                c(0x475569)
                            })
                            .child(text),
                    );
                }
                if let Some(binding) = binding {
                    key = key.child(
                        div()
                            .absolute()
                            .bottom(px(if has_note_label { 21.0 } else { 7.0 }))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .min_w(px(15.0))
                                    .h(px(15.0))
                                    .px(px(3.0))
                                    .rounded_md()
                                    .bg(ca(0x0f172a, if pressed || due { 0.86 } else { 0.7 }))
                                    .border_1()
                                    .border_color(ca(0xffffff, 0.18))
                                    .text_size(px(9.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(0xf8fafc))
                                    .child(binding.to_string()),
                            ),
                    );
                }
                white_els.push(key.into_any_element());
            } else {
                let (top_col, bot_col, border_col) = if wrong_flash.is_some() {
                    (pal.error, shade_hex(pal.error, 0.62), c(pal.error))
                } else if pressed {
                    (pal.accent_hover, pal.accent, ca(0x000000, 0.55))
                } else if due {
                    (pal.success, pal.right_hand, ca(0x000000, 0.55))
                } else if !playable {
                    (shade_black_top, shade_black_bottom, ca(0x000000, 0.4))
                } else {
                    (pal.black_key_light, pal.black_key, ca(0x000000, 0.55))
                };
                let press_drop = if pressed { 2.0 } else { 0.0 };
                let mut key = div()
                    .id(ElementId::named_usize("bkey", pitch as usize))
                    .occlude()
                    .absolute()
                    .top(px(press_drop))
                    .left(px(x))
                    .w(px(col_w.max(5.0)))
                    .h(px(black_h - press_drop))
                    .rounded_b(px(4.0))
                    .border_1()
                    .border_color(border_col)
                    .cursor_pointer()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(c(top_col), 0.0),
                        linear_color_stop(c(bot_col), 1.0),
                    ))
                    .when(playable, |el| el.hover(|s| s.border_color(c(pal.accent))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                            this.mouse_press_key(pitch, window, cx);
                        }),
                    );
                if wrong_flash.is_some()
                    || pressed
                    || due
                    || flash.is_some()
                    || auto_flash.is_some()
                {
                    let (glow, ga) = if let Some(amount) = wrong_flash {
                        (pal.error, 0.9 * amount)
                    } else if pressed {
                        (pal.accent_hover, 0.8)
                    } else if due {
                        (pal.success, 0.6)
                    } else if let Some((amount, hand)) = auto_flash {
                        (pal.hand_bright(hand), 0.8 * amount)
                    } else {
                        (pal.accent_hover, 0.45 * flash.unwrap_or(0.0))
                    };
                    key = key
                        .shadow(vec![gpui::BoxShadow::new(
                            px(0.0),
                            px(0.0),
                            ca(glow, ga * 0.95).into(),
                        )
                        .blur_radius(px(20.0))
                        .spread_radius(px(1.0))])
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(px(24.0))
                                .rounded_t(px(3.0))
                                .bg(linear_gradient(
                                    180.,
                                    linear_color_stop(ca(glow, ga), 0.0),
                                    linear_color_stop(ca(glow, 0.0), 1.0),
                                )),
                        );
                }
                let has_note_label = show_labels && col_w >= 14.0;
                if let Some(binding) = binding
                    && col_w >= 12.0
                {
                    key = key.child(
                        div()
                            .absolute()
                            .bottom(px(if has_note_label { 18.0 } else { 5.0 }))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .min_w(px(13.0))
                                    .h(px(13.0))
                                    .px(px(2.0))
                                    .rounded(px(3.0))
                                    .bg(ca(0xf8fafc, if pressed || due { 0.98 } else { 0.9 }))
                                    .text_size(px(8.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c(0x0f172a))
                                    .child(binding.to_string()),
                            ),
                    );
                }
                if has_note_label {
                    let text = if col_w >= 21.0 {
                        note_name(pitch)
                    } else {
                        note_letter(pitch).to_string()
                    };
                    key = key.child(
                        div()
                            .absolute()
                            .bottom(px(4.0))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .text_size(px(7.8))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if wrong_flash.is_some() || pressed || due {
                                ca(0xffffff, 0.95)
                            } else if !playable {
                                ca(shade_black_text, 0.75)
                            } else {
                                ca(0xcbd5e1, 0.82)
                            })
                            .child(text),
                    );
                }
                black_els.push(key.into_any_element());
            }
        }

        let keyboard = div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(kb_h))
            .bg(c(pal.bg_deep))
            .border_t_1()
            .border_color(c(pal.border_strong))
            .children(white_els)
            .children(black_els);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(playfield)
            .child(keyboard)
            .into_any_element()
    }
}

fn falling_keycap(label: &str, dim: bool) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(16.0))
        .h(px(16.0))
        .px(px(2.0))
        .rounded(px(4.0))
        .bg(ca(0xf8fafc, if dim { 0.58 } else { 0.97 }))
        .border_1()
        .border_color(ca(0x0f172a, if dim { 0.22 } else { 0.50 }))
        .text_size(px(9.5))
        .font_weight(FontWeight::BOLD)
        .text_color(ca(0x0f172a, if dim { 0.68 } else { 1.0 }))
        .child(label.to_string())
        .into_any_element()
}

fn falling_note_label(label: &str, dim: bool, compact: bool) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(16.0))
        .px(px(if compact { 1.0 } else { 4.0 }))
        .rounded(px(4.0))
        .bg(ca(0x08111f, if dim { 0.32 } else { 0.58 }))
        .border_1()
        .border_color(ca(0xffffff, if dim { 0.08 } else { 0.20 }))
        .text_size(px(if compact { 9.0 } else { 10.5 }))
        .font_weight(FontWeight::BOLD)
        .text_color(ca(0xffffff, if dim { 0.64 } else { 1.0 }))
        .child(label.to_string())
        .into_any_element()
}

fn stat_block(label: &'static str, value: String, pal: Palette, color: gpui::Rgba) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(1.0))
        .child(
            div()
                .text_size(px(9.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.text_dim))
                .child(label),
        )
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(FontWeight::BOLD)
                .text_color(color)
                .child(value),
        )
        .into_any_element()
}
