use crate::caelestia_theme::CaelestiaPalette as C;
use crate::{DrawerMode, EqPreset, PulseDeckApp};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::icons::{Icon as MatIcon, Style, Symbol};

fn mat_icon(name: &str, filled: bool, size_px: f32, color: Rgba) -> impl IntoElement {
    let sym = Symbol::named(name)
        .unwrap_or_else(|| Symbol::named("music_note").unwrap())
        .icon()
        .style(Style::Rounded)
        .filled(filled);
    MatIcon::from(sym).size(px(size_px)).color(color)
}

/// Short bidirectional equalizer: bars expand equally upward and downward from center
fn bidirectional_eq(phase: f32, is_playing: bool) -> impl IntoElement {
    let bar_count = 15usize;
    div()
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .children((0..bar_count).map(|i| {
            let amp = if is_playing {
                (0.22 + 0.78 * ((phase * 6.5 + i as f32 * 0.65).sin().abs())).clamp(0.18, 1.0)
            } else {
                0.2
            };
            let half_h = (2.5 + amp * 11.5).round();
            div()
                .w(px(3.0))
                .h(px(half_h * 2.0))
                .rounded(px(999.))
                .bg(if i % 2 == 0 {
                    C::PRIMARY
                } else {
                    C::ON_SURFACE_VARIANT
                })
        }))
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
    let album = app
        .now_playing
        .as_ref()
        .and_then(|t| t.album.as_deref())
        .filter(|a| !a.is_empty())
        .unwrap_or("Featured Mix & Visuals")
        .to_string();

    let phase = app.phase();
    let header_title = match app.drawer_mode {
        DrawerMode::Lyrics => "Lyrics",
        DrawerMode::Queue => "Related & Queue",
        DrawerMode::Equalizer => "Equalizer",
    };

    let related_tracks = app.all_playable_tracks();

    div()
        .w(px(356.))
        .flex_shrink_0()
        .h_full()
        .py(px(16.))
        .pr(px(16.))
        .pl(px(4.))
        .bg(C::SURFACE)
        .child(
            // One single long scrollable card matching reference layout
            div()
                .id("drawer-long-card")
                .w_full()
                .h_full()
                .overflow_y_scroll()
                .rounded(px(24.))
                .bg(C::SURFACE_CONTAINER_LOW)
                .p(px(16.))
                .flex()
                .flex_col()
                .gap(px(16.))
                // Top mix / header row + Float toggle
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child(album),
                        )
                        .child(
                            div()
                                .id("open-floating-btn")
                                .px(px(10.))
                                .py(px(4.))
                                .rounded(px(999.))
                                .cursor_pointer()
                                .bg(C::SURFACE_CONTAINER_HIGH)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .text_color(C::ON_SURFACE)
                                .text_xs()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.floating_player_open = !this.floating_player_open;
                                    cx.notify();
                                }))
                                .child("Float"),
                        ),
                )
                // Hero cover card + title/artist/action + short bidirectional EQ
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .w_full()
                                .h(px(250.))
                                .rounded(px(18.))
                                .bg(C::SURFACE_CONTAINER_HIGH)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(mat_icon("music_note", true, 56.0, C::ON_SURFACE_VARIANT)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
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
                                                .child(artist.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("drawer-add-btn")
                                        .p(px(6.))
                                        .rounded(px(999.))
                                        .cursor_pointer()
                                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.floating_player_open = true;
                                            cx.notify();
                                        }))
                                        .child(mat_icon("add_circle_outline", false, 22.0, C::ON_SURFACE)),
                                ),
                        )
                        .child(bidirectional_eq(phase, app.is_playing)),
                )
                // Section: Related / Queue / Equalizer / Lyrics
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(C::ON_SURFACE)
                                        .child(header_title),
                                )
                                .child(
                                    div()
                                        .id("drawer-mode-pill")
                                        .px(px(10.))
                                        .py(px(4.))
                                        .rounded(px(999.))
                                        .cursor_pointer()
                                        .bg(C::SURFACE_CONTAINER_HIGH)
                                        .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                        .text_color(C::ON_SURFACE_VARIANT)
                                        .text_xs()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let next = match this.drawer_mode {
DrawerMode::Lyrics => DrawerMode::Queue,
DrawerMode::Queue => DrawerMode::Equalizer,
DrawerMode::Equalizer => DrawerMode::Lyrics,
};
this.set_drawer_mode_swipe(next);
cx.notify();
                                        }))
                                        .child("Switch"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.))
                                .children(match app.drawer_mode {
                                    DrawerMode::Queue => vec![
                                        div()
                                            .grid()
                                            .grid_cols(2)
                                            .gap(px(10.))
                                            .children(related_tracks.into_iter().take(4).enumerate().map(|(i, t)| {
                                                let t_play = t.clone();
                                                let sub = t.artist.clone();
                                                div()
                                                    .id(("rel-card", i))
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(6.))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.play_track(t_play.clone());
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        div()
                                                            .w_full()
                                                            .h(px(82.))
                                                            .rounded(px(12.))
                                                            .bg(C::SURFACE_CONTAINER_HIGH)
                                                            .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(mat_icon("play_circle", true, 26.0, C::ON_SURFACE_VARIANT)),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(C::ON_SURFACE)
                                                            .child(t.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(C::ON_SURFACE_VARIANT)
                                                            .child(sub),
                                                    )
                                            }))
                                            .into_any_element(),
                                    ],
                                    DrawerMode::Equalizer => vec![
                                        EqPreset::Flat,
                                        EqPreset::SubBassBoost,
                                        EqPreset::VocalPresence,
                                    ]
                                    .into_iter()
                                    .map(|preset| {
                                        let active = app.eq_preset == preset;
                                        div()
                                            .id(preset.label())
                                            .px(px(14.))
                                            .py(px(10.))
                                            .rounded(px(14.))
                                            .cursor_pointer()
                                            .bg(if active { C::PRIMARY } else { C::SURFACE_CONTAINER_HIGH })
                                            .hover(|s| s.bg(if active { C::PRIMARY } else { C::SURFACE_BRIGHT }))
                                            .text_color(if active { C::ON_PRIMARY } else { C::ON_SURFACE })
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.apply_eq(preset);
                                                cx.notify();
                                            }))
                                            .child(preset.label())
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                                    DrawerMode::Lyrics => vec![
                                        div()
                                            .p(px(12.))
                                            .rounded(px(14.))
                                            .bg(C::SURFACE_CONTAINER_HIGH)
                                            .text_xs()
                                            .text_color(C::ON_SURFACE_VARIANT)
                                            .child("Synced lyrics")
                                            .into_any_element(),
                                    ],
                                }),
                        ),
                )
                // Bottom section inside the same scrollable card: About the artist / visual banner
                .child(
                    div()
                        .w_full()
                        .h(px(136.))
                        .rounded(px(16.))
                        .bg(C::SURFACE_CONTAINER_HIGH)
                        .p(px(14.))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(C::ON_SURFACE)
                                .child("About the artist"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child(if artist.is_empty() {
                                    "Select a track to view artist & stream details."
                                } else {
                                    "Live visual & local audio stream active."
                                }),
                        ),
                ),
        )
}

/// Floatable now-playing card matching the second reference:
/// cover artwork above and a color-tinted bottom control sheet with title, heart, progress, and transport buttons
pub fn render_floating_player(app: &PulseDeckApp, cx: &mut Context<PulseDeckApp>) -> impl IntoElement {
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

    let progress_pct = if app.is_playing {
        ((app.phase() * 0.12) % 1.0).clamp(0.05, 0.98)
    } else {
        0.38
    };

    div()
        .id("floating-player-screen")
        .absolute()
        .left(app.float_pos.x)
        .top(app.float_pos.y)
        .w(app.float_size.width)
        .h(app.float_size.height)
        .rounded(px(24.))
        .bg(C::SURFACE)
        .opacity(0.98)
        .shadow_xl()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(22.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                this.float_dragging = true;
                this.float_last_pos = Some(ev.position);
                cx.notify();
            }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("close-floating-btn")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(999.))
                        .cursor_pointer()
                        .bg(C::SURFACE_CONTAINER_HIGH)
                        .hover(|s| s.bg(C::SURFACE_BRIGHT))
                        .text_color(C::ON_SURFACE)
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.floating_player_open = false;
                            cx.notify();
                        }))
                        .child("Close Float"),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(C::ON_SURFACE_VARIANT)
                        .child("Now Playing"),
                )
                .child(div().w(px(72.))),
        )
        .child(
            div()
                .flex_1()
                .my(px(14.))
                .rounded(px(28.))
                .bg(C::PRIMARY_CONTAINER)
                .flex()
                .items_center()
                .justify_center()
                .p(px(20.))
                .child(
                    div()
                        .w(px(240.))
                        .h(px(240.))
                        .rounded(px(24.))
                        .bg(C::SURFACE_CONTAINER_HIGH)
                        .shadow_xl()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mat_icon("music_note", true, 64.0, C::PRIMARY)),
                ),
        )
        .child(
            div()
                .w_full()
                .p(px(18.))
                .rounded(px(24.))
                .bg(C::SURFACE_CONTAINER_LOW)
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
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_lg()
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
                        )
                        .child(mat_icon("favorite_border", false, 22.0, C::ON_SURFACE_VARIANT)),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .w_full()
                                .h(px(5.))
                                .rounded(px(999.))
                                .bg(C::SURFACE_CONTAINER_HIGHEST)
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress_pct))
                                        .rounded(px(999.))
                                        .bg(C::PRIMARY),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child("0:00")
                                .child("Live"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().w(px(22.)))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(20.))
                                .child(mat_icon("shuffle", false, 20.0, C::ON_SURFACE_VARIANT))
                                .child(
                                    div()
                                        .id("float-prev-btn")
                                        .p(px(10.))
                                        .rounded(px(999.))
                                        .cursor_pointer()
                                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let tracks = this.all_playable_tracks();
                                            if !tracks.is_empty() {
                                                let cur = this
                                                    .now_playing
                                                    .as_ref()
                                                    .and_then(|t| tracks.iter().position(|x| x.id == t.id))
                                                    .unwrap_or(0);
                                                let idx = (cur + tracks.len() - 1) % tracks.len();
                                                this.play_track(tracks[idx].clone());
                                            }
                                            cx.notify();
                                        }))
                                        .child(mat_icon("skip_previous", true, 24.0, C::ON_SURFACE)),
                                )
                                .child(
                                    div()
                                        .id("float-play-btn")
                                        .w(px(52.))
                                        .h(px(52.))
                                        .rounded(px(999.))
                                        .cursor_pointer()
                                        .bg(C::PRIMARY)
                                        .shadow_md()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_play();
                                            cx.notify();
                                        }))
                                        .child(mat_icon(
                                            if app.is_playing { "pause" } else { "play_arrow" },
                                            true,
                                            26.0,
                                            C::ON_PRIMARY,
                                        )),
                                )
                                .child(
                                    div()
                                        .id("float-next-btn")
                                        .p(px(10.))
                                        .rounded(px(999.))
                                        .cursor_pointer()
                                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let tracks = this.all_playable_tracks();
                                            if !tracks.is_empty() {
                                                let cur = this
                                                    .now_playing
                                                    .as_ref()
                                                    .and_then(|t| tracks.iter().position(|x| x.id == t.id))
                                                    .unwrap_or(0);
                                                let idx = (cur + 1) % tracks.len();
                                                this.play_track(tracks[idx].clone());
                                            }
                                            cx.notify();
                                        }))
                                        .child(mat_icon("skip_next", true, 24.0, C::ON_SURFACE)),
                                )
                                .child(mat_icon("repeat", false, 20.0, C::ON_SURFACE_VARIANT)),
                        )
                        .child(
                            div()
                                .id("float-resize-grip")
                                .w(px(22.))
                                .h(px(22.))
                                .rounded(px(8.))
                                .cursor_nwse_resize()
                                .bg(C::SURFACE_CONTAINER_HIGH)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                        this.float_dragging = false;
                                        this.float_resizing = true;
                                        this.float_last_pos = Some(ev.position);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }),
                                )
                                .child(mat_icon("open_in_full", false, 13.0, C::ON_SURFACE_VARIANT)),
                        ),
                ),
        )
}
