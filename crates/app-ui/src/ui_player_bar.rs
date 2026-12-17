use crate::caelestia_theme::CaelestiaPalette as C;
use crate::{DrawerMode, PulseDeckApp};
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

fn expressive_spring(elapsed: f32, duration: f32) -> f32 {
    if elapsed >= duration {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0);
    1.0 - (-5.4 * t).exp() * (9.8 * t).cos()
}

pub fn render_player_bar(app: &PulseDeckApp, cx: &mut Context<PulseDeckApp>) -> impl IntoElement {
    let (title, artist) = app
        .now_playing
        .as_ref()
        .map(|t| (t.title.clone(), t.artist.clone()))
        .unwrap_or_else(|| ("Nothing playing".into(), String::new()));

    let m_shuf = app.spring_val("btn-shuffle");
    let m_prev = app.spring_val("btn-prev");
    let m_play = app.spring_val("btn-play");
    let m_next = app.spring_val("btn-next");
    let m_rep = app.spring_val("btn-repeat");

    let state_s = expressive_spring(app.play_state_at.elapsed().as_secs_f32(), 0.78);
    let (target_play_w, from_play_w, target_play_r, from_play_r) = if app.is_playing {
        (74.0, 52.0, 12.0, 22.0)
    } else {
        (52.0, 74.0, 22.0, 12.0)
    };
    let state_play_w = from_play_w + (target_play_w - from_play_w) * state_s;
    let state_play_r = from_play_r + (target_play_r - from_play_r) * state_s;

    let exp_shuf = 24.0 * m_shuf;
    let exp_prev = 24.0 * m_prev;
    let exp_play = 24.0 * m_play;
    let exp_next = 24.0 * m_next;
    let exp_rep = 24.0 * m_rep;

    let play_w = (state_play_w + exp_play - 0.55 * (exp_prev.max(0.0) + exp_next.max(0.0))).clamp(40.0, 104.0);
    let play_delta = play_w - 63.0;

    let shuf_w = (38.0 + exp_shuf - 0.50 * exp_prev.max(0.0) - 0.12 * play_delta).clamp(28.0, 68.0);
    let prev_w = (44.0 + exp_prev - 0.45 * exp_shuf.max(0.0) - 0.35 * play_delta).clamp(32.0, 74.0);
    let next_w = (44.0 + exp_next - 0.45 * exp_rep.max(0.0) - 0.35 * play_delta).clamp(32.0, 74.0);
    let rep_w = (38.0 + exp_rep - 0.50 * exp_next.max(0.0) - 0.12 * play_delta).clamp(28.0, 68.0);

    let side_radius = |m: f32, active: bool| -> f32 {
        let rest = if active { 12.0 } else { 22.0 };
        (rest + (8.0 - rest) * m).clamp(8.0, 24.0)
    };
    let shuf_r = side_radius(m_shuf, app.shuffle_on);
    let prev_r = side_radius(m_prev, false);
    let play_r = (state_play_r + (8.0 - state_play_r) * m_play).clamp(8.0, 24.0);
    let next_r = side_radius(m_next, false);
    let rep_r = side_radius(m_rep, app.repeat_on);

    // Right-side miniplayer spring buttons & expandable volume pill
    let vol_s = expressive_spring(app.volume_expand_at.elapsed().as_secs_f32(), 0.62);
    let vol_open = if app.volume_expanded { vol_s } else { 1.0 - vol_s }.clamp(0.0, 1.15);
    let m_vol = app.spring_val("btn-vol");
    let vol_slider_w = (96.0 * vol_open).max(0.0);
    let vol_r = (20.0 - 10.0 * m_vol).clamp(8.0, 22.0);
    let effective_vol = if app.muted { 0.0 } else { app.volume };

    let mini_btn = |id: &'static str, icon: &str, active: bool| {
        let m = app.spring_val(id);
        let w = (36.0 + 10.0 * m).clamp(32.0, 48.0);
        let r = (18.0 - 9.0 * m).clamp(8.0, 20.0);
        let fg = if active { C::PRIMARY } else { C::ON_SURFACE_VARIANT };
        let bg = if active { C::SECONDARY_CONTAINER } else { C::SURFACE_CONTAINER_LOW };
        (w, r, fg, bg, icon.to_string(), active)
    };

    let (mic_w, mic_r, mic_fg, mic_bg, mic_ic, mic_act) =
        mini_btn("mini-lyrics", "mic", app.drawer_open && app.drawer_mode == DrawerMode::Lyrics);
    let (que_w, que_r, que_fg, que_bg, que_ic, que_act) =
        mini_btn("mini-queue", "queue_music", app.drawer_open && app.drawer_mode == DrawerMode::Queue);
    let (dev_w, dev_r, dev_fg, dev_bg, dev_ic, dev_act) =
        mini_btn("mini-eq", "equalizer", app.drawer_open && app.drawer_mode == DrawerMode::Equalizer);
    let (pip_w, pip_r, pip_fg, pip_bg, pip_ic, pip_act) =
        mini_btn("mini-pip", "picture_in_picture_alt", false);
    let (ful_w, ful_r, ful_fg, ful_bg, ful_ic, ful_act) =
        mini_btn("mini-full", "fullscreen", false);

    let progress = if app.is_playing {
        (app.phase() * 0.035) % 1.0
    } else {
        0.32
    };

    div()
        .h(px(90.))
        .w_full()
        .px(px(24.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(20.))
        .bg(C::SURFACE_CONTAINER_LOW)
        .child(
            div()
                .w(px(230.))
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .w(px(48.))
                        .h(px(48.))
                        .rounded(px(14.))
                        .bg(C::PRIMARY_CONTAINER)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mat_icon("music_note", true, 22.0, C::ON_PRIMARY_CONTAINER)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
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
                .max_w(px(620.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .h(px(46.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .id("btn-shuffle")
                                .w(px(shuf_w))
                                .h(px(44.))
                                .rounded(px(shuf_r))
                                .cursor_pointer()
                                .bg(if app.shuffle_on { C::SECONDARY } else { C::SECONDARY_CONTAINER })
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-shuffle");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.shuffle_on = !this.shuffle_on;
                                    this.release_btn("btn-shuffle");
                                    cx.notify();
                                }))
                                .child(mat_icon(
                                    "shuffle",
                                    app.shuffle_on,
                                    18.0,
                                    if app.shuffle_on { C::ON_SECONDARY } else { C::ON_SECONDARY_CONTAINER },
                                )),
                        )
                        .child(
                            div()
                                .id("btn-prev")
                                .w(px(prev_w))
                                .h(px(44.))
                                .rounded(px(prev_r))
                                .cursor_pointer()
                                .bg(C::SECONDARY_CONTAINER)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-prev");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.play_prev();
                                    this.release_btn("btn-prev");
                                    cx.notify();
                                }))
                                .child(mat_icon("skip_previous", true, 22.0, C::ON_SECONDARY_CONTAINER)),
                        )
                        .child(
                            div()
                                .id("btn-play")
                                .w(px(play_w))
                                .h(px(44.))
                                .rounded(px(play_r))
                                .cursor_pointer()
                                .bg(C::PRIMARY)
                                .hover(|s| s.bg(C::ON_PRIMARY_CONTAINER))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-play");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_play();
                                    this.release_btn("btn-play");
                                    cx.notify();
                                }))
                                .child(mat_icon(
                                    if app.is_playing { "pause" } else { "play_arrow" },
                                    true,
                                    24.0,
                                    C::ON_PRIMARY,
                                )),
                        )
                        .child(
                            div()
                                .id("btn-next")
                                .w(px(next_w))
                                .h(px(44.))
                                .rounded(px(next_r))
                                .cursor_pointer()
                                .bg(C::SECONDARY_CONTAINER)
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-next");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.play_next();
                                    this.release_btn("btn-next");
                                    cx.notify();
                                }))
                                .child(mat_icon("skip_next", true, 22.0, C::ON_SECONDARY_CONTAINER)),
                        )
                        .child(
                            div()
                                .id("btn-repeat")
                                .w(px(rep_w))
                                .h(px(44.))
                                .rounded(px(rep_r))
                                .cursor_pointer()
                                .bg(if app.repeat_on { C::SECONDARY } else { C::SECONDARY_CONTAINER })
                                .hover(|s| s.bg(C::SURFACE_BRIGHT))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-repeat");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.repeat_on = !this.repeat_on;
                                    this.release_btn("btn-repeat");
                                    cx.notify();
                                }))
                                .child(mat_icon(
                                    "repeat",
                                    app.repeat_on,
                                    18.0,
                                    if app.repeat_on { C::ON_SECONDARY } else { C::ON_SECONDARY_CONTAINER },
                                )),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(16.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(div().text_xs().text_color(C::ON_SURFACE_VARIANT).child("1:08"))
                        .child(
                            div()
                                .flex_1()
                                .h(px(16.))
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .w(relative(progress))
                                        .h(px(6.))
                                        .rounded_l(px(999.))
                                        .rounded_r(px(2.))
                                        .bg(C::PRIMARY),
                                )
                                .child(
                                    div()
                                        .w(px(4.))
                                        .h(px(16.))
                                        .rounded(px(999.))
                                        .bg(C::PRIMARY),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h(px(6.))
                                        .rounded_l(px(2.))
                                        .rounded_r(px(999.))
                                        .bg(C::SECONDARY_CONTAINER)
                                        .px(px(4.))
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .child(
                                            div()
                                                .w(px(4.))
                                                .h(px(4.))
                                                .rounded(px(999.))
                                                .bg(C::PRIMARY),
                                        ),
                                ),
                        )
                        .child(div().text_xs().text_color(C::ON_SURFACE_VARIANT).child("3:36")),
                ),
        )
        .child(
            // Right: Spotify-inspired miniplayer utility row + expandable spring volume pill
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .id("mini-lyrics")
                        .w(px(mic_w))
                        .h(px(36.))
                        .rounded(px(mic_r))
                        .cursor_pointer()
                        .bg(mic_bg)
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("mini-lyrics");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_drawer(DrawerMode::Lyrics);
                            this.release_btn("mini-lyrics");
                            cx.notify();
                        }))
                        .child(mat_icon(&mic_ic, mic_act, 19.0, mic_fg)),
                )
                .child(
                    div()
                        .id("mini-queue")
                        .w(px(que_w))
                        .h(px(36.))
                        .rounded(px(que_r))
                        .cursor_pointer()
                        .bg(que_bg)
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("mini-queue");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_drawer(DrawerMode::Queue);
                            this.release_btn("mini-queue");
                            cx.notify();
                        }))
                        .child(mat_icon(&que_ic, que_act, 19.0, que_fg)),
                )
                .child(
                    div()
                        .id("mini-eq")
                        .w(px(dev_w))
                        .h(px(36.))
                        .rounded(px(dev_r))
                        .cursor_pointer()
                        .bg(dev_bg)
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("mini-eq");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_drawer(DrawerMode::Equalizer);
                            this.release_btn("mini-eq");
                            cx.notify();
                        }))
                        .child(mat_icon(&dev_ic, dev_act, 19.0, dev_fg)),
                )
                .child(
                    // Expandable Volume Pill (click speaker to spring-expand slider; click track to set volume)
                    div()
                        .h(px(36.))
                        .px(px(8.))
                        .rounded(px(vol_r))
                        .bg(if app.volume_expanded { C::SURFACE_CONTAINER_HIGH } else { C::SURFACE_CONTAINER_LOW })
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .id("btn-vol")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("btn-vol");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_volume_expand();
                                    this.release_btn("btn-vol");
                                    cx.notify();
                                }))
                                .child(mat_icon(
                                    if app.muted || app.volume == 0.0 {
                                        "volume_off"
                                    } else if app.volume < 0.5 {
                                        "volume_down"
                                    } else {
                                        "volume_up"
                                    },
                                    true,
                                    19.0,
                                    if app.volume_expanded { C::PRIMARY } else { C::ON_SURFACE_VARIANT },
                                )),
                        )
                        .when(vol_slider_w > 4.0, |el| {
                            el.child(
                                div()
                                    .id("vol-step-pill")
                                    .w(px(vol_slider_w))
                                    .h(px(16.))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        // Cycle smooth volume steps (100% -> 75% -> 45% -> 20% -> 100%)
                                        let next = if this.volume > 0.85 {
                                            0.72
                                        } else if this.volume > 0.55 {
                                            0.42
                                        } else if this.volume > 0.25 {
                                            0.18
                                        } else {
                                            1.0
                                        };
                                        this.set_volume(next);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(4.))
                                            .rounded(px(999.))
                                            .bg(C::SURFACE_CONTAINER_HIGHEST)
                                            .child(
                                                div()
                                                    .w(relative(effective_vol))
                                                    .h_full()
                                                    .rounded(px(999.))
                                                    .bg(C::ON_SURFACE),
                                            ),
                                    ),
                            )
                        }),
                )
                .child(
                    div()
                        .id("mini-pip")
                        .w(px(pip_w))
                        .h(px(36.))
                        .rounded(px(pip_r))
                        .cursor_pointer()
                        .bg(pip_bg)
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("mini-pip");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.floating_player_open = !this.floating_player_open;
                            this.release_btn("mini-pip");
                            cx.notify();
                        }))
                        .child(mat_icon(&pip_ic, pip_act, 19.0, pip_fg)),
                )
                .child(
                    div()
                        .id("mini-full")
                        .w(px(ful_w))
                        .h(px(36.))
                        .rounded(px(ful_r))
                        .cursor_pointer()
                        .bg(ful_bg)
                        .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("mini-full");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.release_btn("mini-full");
                            cx.notify();
                        }))
                        .child(mat_icon(&ful_ic, ful_act, 19.0, ful_fg)),
                ),
        )
}
