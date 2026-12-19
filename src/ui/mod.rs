//! Shared UI assets, helpers and reusable widgets.

pub mod library;
pub mod overlays;
pub mod player;

use crate::model::Hand;
use crate::theme::{Palette, c, ca};
use gpui::prelude::*;
use gpui::{
    AnyElement, AssetSource, ClickEvent, Div, FontWeight, SharedString, Stateful, Window, div, px,
    svg,
};
use std::borrow::Cow;

pub struct Assets;

const ICON_FILES: &[(&str, &[u8])] = &[
    ("icons/play.svg", include_bytes!("../../assets/icons/play.svg")),
    ("icons/pause.svg", include_bytes!("../../assets/icons/pause.svg")),
    ("icons/restart.svg", include_bytes!("../../assets/icons/restart.svg")),
    ("icons/back.svg", include_bytes!("../../assets/icons/back.svg")),
    ("icons/gear.svg", include_bytes!("../../assets/icons/gear.svg")),
    ("icons/heart.svg", include_bytes!("../../assets/icons/heart.svg")),
    ("icons/star.svg", include_bytes!("../../assets/icons/star.svg")),
    ("icons/upload.svg", include_bytes!("../../assets/icons/upload.svg")),
    ("icons/music.svg", include_bytes!("../../assets/icons/music.svg")),
    ("icons/clock.svg", include_bytes!("../../assets/icons/clock.svg")),
    ("icons/loop.svg", include_bytes!("../../assets/icons/loop.svg")),
    ("icons/volume.svg", include_bytes!("../../assets/icons/volume.svg")),
    ("icons/keyboard.svg", include_bytes!("../../assets/icons/keyboard.svg")),
    ("icons/close.svg", include_bytes!("../../assets/icons/close.svg")),
    ("icons/check.svg", include_bytes!("../../assets/icons/check.svg")),
    ("icons/search.svg", include_bytes!("../../assets/icons/search.svg")),
    ("icons/trophy.svg", include_bytes!("../../assets/icons/trophy.svg")),
    ("icons/skip.svg", include_bytes!("../../assets/icons/skip.svg")),
    ("icons/metronome.svg", include_bytes!("../../assets/icons/metronome.svg")),
    ("icons/plus.svg", include_bytes!("../../assets/icons/plus.svg")),
    ("icons/minus.svg", include_bytes!("../../assets/icons/minus.svg")),
    ("icons/chevron_left.svg", include_bytes!("../../assets/icons/chevron_left.svg")),
    ("icons/chevron_right.svg", include_bytes!("../../assets/icons/chevron_right.svg")),
    ("icons/target.svg", include_bytes!("../../assets/icons/target.svg")),
    ("icons/display.svg", include_bytes!("../../assets/icons/display.svg")),
];

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICON_FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICON_FILES
            .iter()
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

pub fn icon(path: &'static str, size: f32, color: impl Into<gpui::Hsla>) -> impl IntoElement {
    svg()
        .path(path)
        .flex_none()
        .size(px(size))
        .text_color(color)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    kind: BtnKind,
    pal: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(36.0))
        .px(px(14.0))
        .rounded_lg()
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
        .on_click(on_click);
    match kind {
        BtnKind::Primary => base
            .bg(c(pal.accent))
            .text_color(c(0xffffff))
            .hover(|s| s.bg(c(pal.accent_hover))),
        BtnKind::Secondary => base
            .bg(c(pal.panel_alt))
            .text_color(c(pal.text))
            .border_1()
            .border_color(c(pal.border))
            .hover(|s| s.bg(c(pal.panel_hover)).border_color(c(pal.border_strong))),
        BtnKind::Ghost => base.text_color(c(pal.text_muted)).hover(|s| {
            s.bg(c(pal.panel_hover)).text_color(c(pal.text))
        }),
        BtnKind::Danger => base
            .bg(c(pal.error))
            .text_color(c(0xffffff))
            .hover(|s| s.bg(c(pal.error)).opacity(0.9)),
    }
}

/// Square icon-only button.
pub fn icon_button(
    id: impl Into<gpui::ElementId>,
    icon_path: &'static str,
    size: f32,
    icon_size: f32,
    active: bool,
    pal: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded_lg()
        .cursor_pointer()
        .child(icon(icon_path, icon_size, if active { c(pal.accent_hover) } else { c(pal.text_muted) }))
        .on_click(on_click);
    if active {
        base.bg(c(pal.accent_soft))
            .hover(|s| s.bg(c(pal.panel_hover)))
    } else {
        base.hover(|s| s.bg(c(pal.panel_hover)))
    }
}

/// Small text button used for playable-range controls.
pub fn range_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    pal: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px_2()
        .rounded_lg()
        .border_1()
        .border_color(c(pal.border))
        .bg(c(pal.panel_alt))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(pal.text_muted))
        .hover(|s| {
            s.border_color(c(pal.accent_hover))
                .bg(c(pal.panel_hover))
                .text_color(c(pal.text))
        })
        .on_click(on_click)
        .child(label)
}

/// Small toggle switch. Purely visual; wrap it in a clickable row.
pub fn toggle_switch(on: bool, pal: &Palette) -> impl IntoElement {
    let knob_x = if on { 20.0 } else { 3.0 };
    div()
        .relative()
        .flex_none()
        .w(px(42.0))
        .h(px(24.0))
        .rounded_full()
        .bg(if on { c(pal.accent) } else { c(pal.border_strong) })
        .child(
            div()
                .absolute()
                .top(px(3.0))
                .left(px(knob_x))
                .size(px(18.0))
                .rounded_full()
                .bg(c(0xffffff))
                .shadow_sm(),
        )
}

/// Small colored dot identifying a hand (blue = left, green = right).
pub fn hand_dot(hand: Hand, size: f32, pal: &Palette) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .bg(c(pal.hand_bright(hand)))
}

pub fn keycap(label: impl Into<SharedString>, pal: &Palette) -> impl IntoElement {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(26.0))
        .h(px(24.0))
        .px(px(7.0))
        .rounded_md()
        .bg(c(pal.panel_alt))
        .border_1()
        .border_color(c(pal.border_strong))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(pal.text))
        .child(label)
}

pub fn star_row(stars: u8, size: f32, pal: &Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .children((0..3).map(move |i| {
            let filled = i < stars as usize;
            icon(
                "icons/star.svg",
                size,
                if filled {
                    c(pal.gold)
                } else {
                    ca(pal.text_dim, 0.35)
                },
            )
        }))
}

/// Decorative mini piano keyboard used on song artwork.
pub fn keys_decoration(pal: &Palette) -> AnyElement {
    let white = if pal.is_light { 0xffffff } else { 0xf8fafc };
    let mut row = div()
        .relative()
        .flex()
        .flex_row()
        .items_start()
        .h(px(46.0))
        .w(px(132.0));
    for i in 0..8 {
        row = row.child(
            div()
                .flex_none()
                .w(px(15.0))
                .h(px(46.0))
                .mr(px(2.0))
                .rounded_b(px(2.0))
                .bg(ca(white, if i % 2 == 0 { 0.24 } else { 0.18 })),
        );
    }
    // black keys at C#, D#, F#, G#, A# boundaries in one octave + repeat
    for boundary in [1usize, 2, 4, 5, 6, 8, 9, 11, 12, 13] {
        let x = boundary as f32 * 17.0 - 5.0;
        row = row.child(
            div()
                .absolute()
                .top_0()
                .left(px(x))
                .w(px(9.0))
                .h(px(28.0))
                .rounded_b(px(2.0))
                .bg(ca(0x000000, 0.55)),
        );
    }
    row.into_any_element()
}

