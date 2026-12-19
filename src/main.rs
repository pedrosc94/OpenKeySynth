mod app;
mod audio;
mod display;
mod game;
mod midi_import;
mod midi_input;
mod model;
mod perf;
mod songs;
mod storage;
mod theme;
mod ui;

use app::{Screen, SynthApp};
use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, ExternalPaths, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent,
    MouseUpEvent, Render, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_platform::application;
use ui::Assets;

impl Render for SynthApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Apply saved window mode/resolution once the native window exists.
        if self.pending_window_apply {
            self.apply_window_settings(window, cx);
        }
        // Advance gameplay once per rendered frame using real elapsed time, then
        // keep requesting frames while something is actively animating/playing so
        // the motion is synchronized with the display refresh rate.
        self.on_render_tick(cx);
        self.perf.record_frame(std::time::Instant::now());
        let palette = self.palette;
        let mut root = div()
            .id("app-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::c(palette.bg))
            .text_color(theme::c(palette.text))
            .font_family("Segoe UI")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.on_key_down(event, window, cx);
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _window, cx| {
                this.on_key_up(event, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    if this.search_active {
                        this.search_active = false;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.mouse_release_key(cx);
                }),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                let paths: Vec<std::path::PathBuf> = paths.0.iter().cloned().collect();
                window.focus(&this.focus_handle, cx);
                this.import_midi_paths(paths, cx);
            }));

        let content = match self.screen {
            Screen::Library => self.render_library(window, cx),
            Screen::Player => self.render_player(window, cx),
        };
        root = root.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(content),
        );
        let overlays = self.render_overlays(cx);
        if self.wants_continuous_frames() {
            if self.target_frame_interval().is_none() {
                window.request_animation_frame();
            } else {
                self.schedule_vsync_tick(window, cx);
            }
        }
        root.children(overlays)
    }
}

fn main() {
    application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            let saved = storage::load_settings();
            let restore_bounds = Bounds::centered(None, size(px(1480.0), px(920.0)), cx);
            let window_bounds = match saved.window_mode {
                storage::WindowMode::Windowed => WindowBounds::Windowed(restore_bounds),
                storage::WindowMode::FullscreenWindow | storage::WindowMode::FullScreen => {
                    WindowBounds::Fullscreen(restore_bounds)
                }
            };
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(window_bounds),
                    titlebar: Some(TitlebarOptions {
                        title: Some("OpenKeySynth".into()),
                        ..Default::default()
                    }),
                    app_id: Some("openkeysynth".into()),
                    window_min_size: Some(size(px(1120.0), px(720.0))),
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| SynthApp::new(window, cx)),
            )
            .detach();
            cx.activate(true);
        });
}
