use crate::caelestia_theme::CaelestiaPalette as C;
use crate::{DrawerMode, EqPreset, PulseDeckApp};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    icons::{Icon as MatIcon, Style, Symbol},
    prelude::*,
};

fn mat_icon(name: &str, filled: bool, size_px: f32, color: Rgba) -> impl IntoElement {
    let sym = Symbol::named(name)
        .unwrap_or_else(|| Symbol::named("music_note").unwrap())
        .icon()
        .style(Style::Rounded)
        .filled(filled);
    MatIcon::from(sym).size(px(size_px)).color(color)
}

pub fn render_right_panel(app: &PulseDeckApp, cx: &mut Context<PulseDeckApp>) -> impl IntoElement {
    let title = app
        .now_playing
        .as_ref()
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "Nothing playing".into());
    let artist = app
        .now_playing
        .as_ref()
        .map(|t| t.artist.clone())
        .unwrap_or_default();

    let phase = app.phase();
    let viz_bars = (0..18).map(|i| {
        let h = if app.is_playing {
            8.0 + ((phase * 5.5 + i as f32 * 0.7).sin().abs() * 22.0)
        } else {
            6.0
        };
        div()
            .w(px(3.))
            .h(px(h))
            .rounded(px(999.))
            .bg(C::PRIMARY)
    });

    let header_title = match app.drawer_mode {
        DrawerMode::Lyrics => "Lyrics",
        DrawerMode::Queue => "Up Next",
        DrawerMode::Equalizer => "Equalizer",
    };

    div()
        .w(px(320.))
        .h_full()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .bg(C::SURFACE_CONTAINER_LOW)
        .child(
            div()
                .p(px(20.))
                .rounded(px(24.))
                .bg(C::SURFACE_CONTAINER)
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(176.))
                        .h(px(176.))
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            MaterialShape::new(
                                "cover-shape",
                                if app.is_playing {
                                    ShapeKind::Sunny
                                } else {
                                    ShapeKind::ClamShell
                                },
                            )
                            .animated(true)
                            .size(176.0)
                            .color(ColorRole::PRIMARY_CONTAINER)
                            .rotation(if app.is_playing { (phase * 18.0) % 360.0 } else { 0.0 }),
                        )
                        .child(mat_icon("music_note", true, 42.0, C::ON_PRIMARY_CONTAINER)),
                )
                .child(
                    div()
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .children(viz_bars),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::BOLD)
                                .text_color(C::ON_SURFACE)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child(artist),
                        ),
                ),
        )
        .child(
            div()
                .flex_1()
                .p(px(18.))
                .rounded(px(24.))
                .bg(C::SURFACE_CONTAINER)
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(C::ON_SURFACE)
                                .child(header_title),
                        )
                        .child(
                            div()
                                .id("drawer-mode-pill")
                                .px(px(12.0 + 8.0 * app.spring_val("drawer-mode-pill")))
                                .py(px(5.))
                                .rounded(px((22.0 - 13.0 * app.spring_val("drawer-mode-pill")).clamp(8.0, 24.0)))
                                .cursor_pointer()
                                .bg(C::SECONDARY_CONTAINER)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .text_color(C::ON_SECONDARY_CONTAINER)
                                .text_xs()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("drawer-mode-pill");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.drawer_mode = match this.drawer_mode {
                                        DrawerMode::Lyrics => DrawerMode::Queue,
                                        DrawerMode::Queue => DrawerMode::Equalizer,
                                        DrawerMode::Equalizer => DrawerMode::Lyrics,
                                    };
                                    this.release_btn("drawer-mode-pill");
                                    cx.notify();
                                }))
                                .child("Switch"),
                        ),
                )
                .children(match app.drawer_mode {
                    DrawerMode::Equalizer => vec![
                        EqPreset::Flat,
                        EqPreset::SubBassBoost,
                        EqPreset::VocalPresence,
                    ]
                    .into_iter()
                    .map(|preset| {
                        let active = app.eq_preset == preset;
                        let hold = app.spring_val(preset.label());
                        div()
                            .id(preset.label())
                            .px(px(14.0 + 8.0 * hold))
                            .py(px(10.))
                            .rounded(px((22.0 - 12.0 * hold).clamp(8.0, 24.0)))
                            .cursor_pointer()
                            .bg(if active { C::PRIMARY } else { C::SURFACE_CONTAINER_HIGH })
                            .hover(|s| s.bg(if active { C::PRIMARY } else { C::SURFACE_BRIGHT }))
                            .text_color(if active { C::ON_PRIMARY } else { C::ON_SURFACE })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.press_btn(preset.label());
                                cx.notify();
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_eq(preset);
                                this.release_btn(preset.label());
                                cx.notify();
                            }))
                            .child(preset.label())
                            .into_any_element()
                    })
                    .collect::<Vec<_>>(),
                    DrawerMode::Queue => app
                        .all_playable_tracks()
                        .into_iter()
                        .take(6)
                        .enumerate()
                        .map(|(i, t)| {
                            let t_play = t.clone();
                            div()
                                .id(("q-item", i))
                                .px(px(12.))
                                .py(px(8.))
                                .rounded(px(12.))
                                .cursor_pointer()
                                .bg(C::SURFACE_CONTAINER_HIGH)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.play_track(t_play.clone());
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(C::ON_SURFACE)
                                        .child(t.title),
                                )
                                .into_any_element()
                        })
                        .collect::<Vec<_>>(),
                    DrawerMode::Lyrics => vec![
                        div()
                            .text_sm()
                            .text_color(C::ON_SURFACE_VARIANT)
                            .child("Synced lyrics")
                            .into_any_element(),
                    ],
                }),
        )
}
