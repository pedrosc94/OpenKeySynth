//! Library screen: sidebar filters, search, song cards and MIDI import.

use crate::app::{LibFilter, SettingsTab, SynthApp};
use crate::game::format_time;
use crate::theme::{Palette, artwork_colors, c, ca};
use crate::ui::{BtnKind, button, icon, keys_decoration, star_row};
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, ElementId, FontWeight, SharedString, Window, div, linear_color_stop,
    linear_gradient, px, relative,
};

impl SynthApp {
    pub fn render_library(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(c(pal.bg))
            .child(self.render_sidebar(cx))
            .child(self.render_library_main(cx))
            .into_any_element()
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let logo = div()
            .flex()
            .items_center()
            .gap_3()
            .px_2()
            .mb_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_none()
                    .size(px(40.0))
                    .rounded_lg()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(c(0x6366f1), 0.),
                        linear_color_stop(c(0x22d3ee), 1.),
                    ))
                    .child(icon("icons/music.svg", 22.0, c(0xffffff))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .child("OpenKeySynth"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .child("Piano for everyone"),
                    ),
            );

        let section = |label: &'static str| {
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(pal.text_dim))
                .px_2()
                .mt_4()
                .mb_1()
                .child(label)
        };

        let mut sidebar = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(232.0))
            .h_full()
            .bg(c(pal.bg_deep))
            .border_r_1()
            .border_color(c(pal.border))
            .px_3()
            .pt_5()
            .pb_4()
            .child(logo)
            .child(section("LIBRARY"))
            .child(self.sidebar_item(cx, "nav-all", LibFilter::All, "icons/music.svg", &pal))
            .child(self.sidebar_item(cx, "nav-fav", LibFilter::Favorites, "icons/heart.svg", &pal))
            .child(self.sidebar_item(cx, "nav-imported", LibFilter::Imported, "icons/upload.svg", &pal))
            .child(section("DIFFICULTY"))
            .child(self.sidebar_item(cx, "nav-beginner", LibFilter::Beginner, "icons/star.svg", &pal))
            .child(self.sidebar_item(cx, "nav-easy", LibFilter::Easy, "icons/star.svg", &pal))
            .child(self.sidebar_item(cx, "nav-intermediate", LibFilter::Intermediate, "icons/star.svg", &pal))
            .child(self.sidebar_item(cx, "nav-advanced", LibFilter::Advanced, "icons/star.svg", &pal))
            .child(div().flex_1());

        // Connection status card.
        let audio_ok = self.audio.is_available();
        let audio_text = if audio_ok { "Audio ready" } else { "Audio unavailable" };
        let midi_text = match (&self.midi.connected, &self.midi.error) {
            (Some(name), _) => name.clone(),
            (None, Some(_)) => "MIDI unavailable".to_string(),
            (None, None) => "No MIDI device".to_string(),
        };
        let status = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .mb_3()
            .rounded_lg()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(7.0)).rounded_full().bg(c(if audio_ok { pal.success } else { pal.error })))
                    .child(div().text_xs().text_color(c(pal.text_muted)).truncate().child(audio_text)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(7.0)).rounded_full().bg(c(if self.midi.connected.is_some() { pal.success } else { pal.text_dim })))
                    .child(div().text_xs().text_color(c(pal.text_muted)).truncate().child(midi_text)),
            );
        sidebar = sidebar.child(status);

        let settings_btn = div()
            .id("sidebar-settings")
            .flex()
            .items_center()
            .gap_3()
            .h(px(40.0))
            .px_3()
            .rounded_lg()
            .cursor_pointer()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(c(pal.text_muted))
            .hover(|s| s.bg(c(pal.panel_hover)).text_color(c(pal.text)))
            .child(icon("icons/gear.svg", 17.0, c(pal.text_muted)))
            .child("Settings")
            .on_click(cx.listener(|this, _, _, cx| this.open_settings(SettingsTab::General, cx)));
        sidebar.child(settings_btn).into_any_element()
    }

    fn sidebar_item(
        &self,
        cx: &mut Context<Self>,
        id: &'static str,
        filter: LibFilter,
        icon_path: &'static str,
        pal: &Palette,
    ) -> AnyElement {
        let active = self.lib_filter == filter;
        let count = self.count_for_filter(filter);
        let label = filter.label();
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_3()
            .h(px(36.0))
            .px_3()
            .mb(px(2.0))
            .rounded_lg()
            .cursor_pointer()
            .text_sm()
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
            .text_color(if active { c(pal.text) } else { c(pal.text_muted) })
            .when(active, |s| s.bg(c(pal.accent_soft)))
            .hover(|s| s.bg(c(pal.panel_hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.lib_filter = filter;
                this.search_active = false;
                cx.notify();
            }))
            .child(icon(
                icon_path,
                15.0,
                if active { c(pal.accent_hover) } else { c(pal.text_dim) },
            ))
            .child(div().flex_1().truncate().child(label))
            .child(
                div()
                    .text_xs()
                    .text_color(c(pal.text_dim))
                    .child(count.to_string()),
            )
            .into_any_element()
    }

    fn render_search_box(&self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let active = self.search_active;
        let query = self.search_query.clone();
        let has_query = !query.is_empty();
        let text: SharedString = if query.is_empty() {
            if active {
                "|".into()
            } else {
                "Search songs...".into()
            }
        } else if active {
            format!("{query}|").into()
        } else {
            query.clone().into()
        };
        div()
            .id("library-search")
            .flex()
            .items_center()
            .gap_2()
            .h(px(38.0))
            .w(px(270.0))
            .px_3()
            .rounded_lg()
            .bg(c(pal.panel))
            .border_1()
            .border_color(if active { c(pal.accent) } else { c(pal.border) })
            .cursor_text()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.search_active = true;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(icon("icons/search.svg", 15.0, c(pal.text_dim)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(if query.is_empty() && !active {
                        c(pal.text_dim)
                    } else {
                        c(pal.text)
                    })
                    .child(text),
            )
            .when(has_query, |this| {
                this.child(
                    div()
                        .id("search-clear")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(20.0))
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|s| s.bg(c(pal.panel_hover)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.search_query.clear();
                            this.search_active = true;
                            cx.stop_propagation();
                            cx.notify();
                        }))
                        .child(icon("icons/close.svg", 12.0, c(pal.text_muted))),
                )
            })
            .when(!active && !has_query, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(6.0))
                        .h(px(20.0))
                        .rounded_md()
                        .bg(c(pal.panel_alt))
                        .text_size(px(10.0))
                        .text_color(c(pal.text_dim))
                        .child("/"),
                )
            })
            .into_any_element()
    }

    fn render_library_main(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let indices = self.filtered_songs();
        let total = self.songs.len();
        let title: SharedString = if !self.search_query.trim().is_empty() {
            format!("Search: “{}”", self.search_query.trim()).into()
        } else {
            self.lib_filter.label().into()
        };
        let subtitle: SharedString = if indices.len() == total {
            format!("{total} songs in your library").into()
        } else {
            format!("Showing {} of {total} songs", indices.len()).into()
        };

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .px_8()
            .pt_6()
            .pb_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(c(pal.text_muted))
                            .child(subtitle),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .child(self.render_search_box(cx))
                    .child(
                        div()
                            .id("sort-cycle")
                            .flex()
                            .items_center()
                            .gap_2()
                            .h(px(38.0))
                            .px_3()
                            .rounded_lg()
                            .bg(c(pal.panel))
                            .border_1()
                            .border_color(c(pal.border))
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c(pal.text_muted))
                            .hover(|s| s.bg(c(pal.panel_hover)).text_color(c(pal.text)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sort_mode = this.sort_mode.next();
                                cx.notify();
                            }))
                            .child(format!("Sort: {}", self.sort_mode.label())),
                    )
                    .child(button(
                        "import-header",
                        "Import MIDI",
                        BtnKind::Primary,
                        &pal,
                        cx.listener(|this, _, _, cx| this.begin_import(cx)),
                    )),
            );

        let mut grid = div().flex().flex_row().flex_wrap().gap_4().pb_8();
        if indices.is_empty() {
            let is_search = !self.search_query.trim().is_empty();
            grid = grid.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .w_full()
                    .h(px(360.0))
                    .rounded_xl()
                    .bg(c(pal.panel))
                    .border_1()
                    .border_color(c(pal.border))
                    .child(icon("icons/music.svg", 40.0, c(pal.text_dim)))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if is_search { "No songs match your search" } else { "Nothing here yet" }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(c(pal.text_muted))
                            .child(if is_search {
                                "Try a different title, composer or clear the search."
                            } else {
                                "Import a MIDI file or pick another category from the sidebar."
                            }),
                    )
                    .child(button(
                        "empty-reset",
                        if is_search { "Clear search" } else { "Show all songs" },
                        BtnKind::Secondary,
                        &pal,
                        cx.listener(|this, _, _, cx| {
                            this.search_query.clear();
                            this.search_active = false;
                            this.lib_filter = LibFilter::All;
                            cx.notify();
                        }),
                    )),
            );
        } else {
            for idx in indices {
                grid = grid.child(self.song_card(idx, cx));
            }
            grid = grid.child(self.import_card(cx));
        }

        // Ambient glow pulse runs on the app's frame clock so it respects the
        // menu FPS limit instead of asking GPUI for its own animation frames.
        let elapsed = self
            .now
            .duration_since(self.ambient_epoch)
            .as_secs_f32();
        let pulse =
            0.5 - 0.5 * ((elapsed / 9.0) * std::f32::consts::TAU).cos();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top(px(-180.0))
                            .right(px(120.0))
                            .size(px(520.0))
                            .rounded_full()
                            .bg(ca(if pal.is_light { pal.accent } else { 0x6366f1 }, 0.10))
                            .shadow(vec![gpui::BoxShadow::new(
                                px(0.0),
                                px(0.0),
                                ca(if pal.is_light { pal.accent } else { 0x6366f1 }, 0.18).into(),
                            )
                            .blur_radius(px(110.0))
                            .spread_radius(px(18.0))])
                            .opacity(0.35 + 0.45 * pulse),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(-140.0))
                            .left(px(120.0))
                            .size(px(480.0))
                            .rounded_full()
                            .bg(ca(pal.right_hand, 0.07))
                            .shadow(vec![gpui::BoxShadow::new(
                                px(0.0),
                                px(0.0),
                                ca(pal.right_hand, 0.14).into(),
                            )
                            .blur_radius(px(120.0))
                            .spread_radius(px(18.0))])
                            .opacity(0.28 + 0.36 * pulse),
                    ),
            )
            .child(header)
            .child(
                div()
                    .id("library-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_8()
                    .child(grid),
            )
            .into_any_element()
    }

    fn song_card(&self, idx: usize, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        let song = &self.songs[idx];
        let progress = self.progress.get(&song.id);
        let (g1, g2) = artwork_colors(song.color_seed());
        let favorite = progress.is_some_and(|p| p.favorite);
        let stars = progress.map(|p| p.stars).unwrap_or(0);
        let best_score = progress.map(|p| p.best_score).unwrap_or(0);
        let practiced = progress.is_some_and(|p| p.has_played());
        let accuracy = progress.map(|p| p.best_accuracy).unwrap_or(0.0);

        let artwork = div()
            .relative()
            .w_full()
            .h(px(88.0))
            .flex_none()
            .overflow_hidden()
            .bg(linear_gradient(
                135.,
                linear_color_stop(c(g1), 0.),
                linear_color_stop(c(g2), 1.),
            ))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(linear_gradient(
                        118.,
                        linear_color_stop(ca(0xffffff, 0.16), 0.0),
                        linear_color_stop(ca(0xffffff, 0.0), 0.52),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .right(px(-6.0))
                    .bottom(px(-4.0))
                    .child(keys_decoration(&pal)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.0))
                    .left(px(12.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(22.0))
                            .px_2()
                            .rounded_full()
                            .bg(ca(0x000000, 0.32))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(ca(0xffffff, 0.92))
                            .child(format!("Lv {} · {}", song.difficulty, song.difficulty_label())),
                    )
                    .when(!song.is_builtin(), |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(22.0))
                                .px_2()
                                .rounded_full()
                                .bg(ca(0x000000, 0.32))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ca(0xffffff, 0.92))
                                .child("MIDI"),
                        )
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.0))
                    .right(px(12.0))
                    .when(stars > 0, |this| this.child(star_row(stars, 13.0, &pal))),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(7.0))
                    .left(px(12.0))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ca(0xffffff, 0.8))
                    .child(song.category.clone()),
            );

        let heart_button = div()
            .id(ElementId::named_usize("fav", idx))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(26.0))
            .rounded_full()
            .cursor_pointer()
            .hover(|s| s.bg(c(pal.panel_hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_favorite(idx, cx);
            }))
            .child(icon(
                "icons/heart.svg",
                15.0,
                if favorite {
                    c(pal.error)
                } else {
                    ca(pal.text_dim, 0.6)
                },
            ));

        let footer = if practiced {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(c(pal.text_muted))
                        .child(if best_score > 0 {
                            format!("Best {best_score}")
                        } else {
                            "Practiced".to_string()
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(4.0))
                        .rounded_full()
                        .bg(c(pal.border))
                        .child(
                            div()
                                .h_full()
                                .w(relative(accuracy.clamp(0.04, 1.0)))
                                .rounded_full()
                                .bg(c(if stars >= 3 { pal.gold } else { pal.accent })),
                        ),
                )
        } else {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(c(pal.text_dim))
                        .child("Not played yet"),
                )
                .child(div().flex_1())
                .child(icon("icons/chevron_right.svg", 14.0, c(pal.text_dim)))
        };

        let title = song.title.clone();
        let composer = song.composer.clone();
        let duration = format_time(song.duration);
        let bpm = song.bpm.round() as u32;
        let notes = song.notes.len();

        div()
            .id(ElementId::named_usize("song-card", idx))
            .flex()
            .flex_col()
            .flex_none()
            .w(px(270.0))
            .h(px(208.0))
            .rounded_xl()
            .bg(c(pal.panel))
            .border_1()
            .border_color(c(pal.border))
            .overflow_hidden()
            .cursor_pointer()
            .hover(|s| s.border_color(c(pal.accent)).bg(c(pal.panel_alt)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_song(idx, window, cx);
            }))
            .child(artwork)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .px(px(14.0))
                    .pt(px(10.0))
                    .pb(px(12.0))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(15.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c(pal.text))
                                            .truncate()
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(c(pal.text_muted))
                                            .truncate()
                                            .child(composer),
                                    ),
                            )
                            .child(heart_button),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .mb_2()
                            .text_size(px(11.0))
                            .text_color(c(pal.text_dim))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(icon("icons/clock.svg", 12.0, c(pal.text_dim)))
                                    .child(duration),
                            )
                            .child(format!("{bpm} BPM"))
                            .child(format!("{notes} notes")),
                    )
                    .child(footer),
            )
            .into_any_element()
    }

    fn import_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.palette;
        div()
            .id("import-card")
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .w(px(270.0))
            .h(px(208.0))
            .rounded_xl()
            .border_1()
            .border_dashed()
            .border_color(c(pal.border_strong))
            .cursor_pointer()
            .hover(|s| s.border_color(c(pal.accent)).bg(c(pal.panel_alt)))
            .on_click(cx.listener(|this, _, _, cx| this.begin_import(cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(46.0))
                    .rounded_full()
                    .bg(c(pal.accent_soft))
                    .child(icon("icons/upload.svg", 21.0, c(pal.accent_hover))),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Import MIDI"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(c(pal.text_muted))
                    .child("Click to browse or drop a .mid file anywhere"),
            )
            .into_any_element()
    }

}
