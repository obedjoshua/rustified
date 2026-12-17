use crate::caelestia_theme::CaelestiaPalette as C;
use crate::{NavTab, PulseDeckApp};
use core_engine::LocalMixRecurrence;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    icons::{Icon as MatIcon, Style, Symbol},
    prelude::*,
};

fn nav_icon(name: &str, filled: bool, color: Rgba) -> impl IntoElement {
    let sym = Symbol::named(name)
        .unwrap_or_else(|| Symbol::named("circle").unwrap())
        .icon()
        .style(Style::Rounded)
        .filled(filled);
    MatIcon::from(sym).size(px(20.0)).color(color)
}



fn nav_swipe(elapsed: f32, duration: f32) -> f32 {
    if elapsed >= duration {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0);
    // Smooth cubic-quintic swipe curve with gentle settle
    let ease = 1.0 - (1.0 - t).powi(4);
    let settle = (t * std::f32::consts::PI).sin() * (1.0 - t).powi(2) * 0.03;
    (ease + settle).clamp(0.0, 1.0)
}

pub fn render_sidebar(app: &PulseDeckApp, cx: &mut Context<PulseDeckApp>) -> impl IntoElement {
    let nav_items: [(NavTab, &'static str, &'static str); 5] = [
        (NavTab::Home, "Home", "home"),
        (NavTab::Explore, "Explore", "explore"),
        (NavTab::LocalVault, "Library", "library_music"),
        (NavTab::AiRadio, "Mixes", "auto_awesome"),
        (NavTab::Downloads, "Downloads", "download"),
    ];

    let tab_index = |t: NavTab| -> f32 {
        match t {
            NavTab::Home => 0.0,
            NavTab::Explore => 1.0,
            NavTab::LocalVault => 2.0,
            NavTab::AiRadio => 3.0,
            NavTab::Downloads => 4.0,
        }
    };

    let s = nav_swipe(app.tab_changed_at.elapsed().as_secs_f32(), 0.48);
    let from_idx = tab_index(app.prev_tab);
    let to_idx = tab_index(app.active_tab);
    let cur_idx = from_idx + (to_idx - from_idx) * s;
    let row_pitch = 48.0;
    let velocity_stretch = ((to_idx - from_idx).abs() * (1.0 - s).max(0.0) * 8.0).min(12.0);
    let pill_top = (cur_idx * row_pitch - velocity_stretch * 0.5).max(0.0);
    let pill_h = 44.0 + velocity_stretch;

    div()
        .w(px(244.))
        .flex_shrink_0()
        .h_full()
        .py(px(16.))
        .pl(px(16.))
        .pr(px(4.))
        .bg(C::SURFACE)
        .child(
            // Floating rounded sidebar surface
            div()
                .w_full()
                .h_full()
                .p(px(14.))
                .rounded(px(26.))
                .bg(C::SURFACE_CONTAINER_LOW)
                .shadow_lg()
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .child(
                            div()
                                .px(px(12.))
                                .pt(px(4.))
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(C::ON_SURFACE)
                                .child("PulseDeck"),
                        )
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .absolute()
                                        .left(px((1.0 - s) * (if to_idx >= from_idx { -18.0 } else { 18.0 })))
                                        .right(px((1.0 - s) * (if to_idx >= from_idx { 18.0 } else { -18.0 })))
                                        .top(px(pill_top))
                                        .h(px(pill_h))
                                        .rounded(px(999.))
                                        .bg(C::SURFACE_CONTAINER_HIGHEST),
                                )
                                .children(nav_items.iter().map(|item| {
                                    let (tab, label, icon_name) = *item;
                                    let active = app.active_tab == tab;
                                    let hold = app.spring_val(label);
                                    let r = (22.0 - 10.0 * hold).clamp(10.0, 22.0);
                                    let pad_l = 14.0 + 4.0 * hold;
                                    let content_color = if active {
                                        C::ON_SURFACE
                                    } else {
                                        C::ON_SURFACE_VARIANT
                                    };
                                    let dl_count = if tab == NavTab::Downloads {
                                        app.downloaded_ids.len() + app.downloading_ids.len()
                                    } else {
                                        0
                                    };

                                    div()
                                        .id(label)
                                        .relative()
                                        .h(px(44.))
                                        .pl(px(pad_l))
                                        .pr(px(12.))
                                        .rounded(px(r))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .hover(|st| {
                                            if active {
                                                st
                                            } else {
                                                st.bg(C::SURFACE_CONTAINER_HIGH)
                                            }
                                        })
                                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                            this.press_btn(label);
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.select_tab_with_key(tab, label);
                                            this.release_btn(label);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(12.))
                                                .child(nav_icon(icon_name, active, content_color))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(if active {
                                                            FontWeight::SEMIBOLD
                                                        } else {
                                                            FontWeight::MEDIUM
                                                        })
                                                        .text_color(content_color)
                                                        .child(label),
                                                ),
                                        )
                                        .when(dl_count > 0, |el| {
                                            el.child(
                                                div()
                                                    .px(px(8.))
                                                    .py(px(2.))
                                                    .rounded(px(999.))
                                                    .bg(C::SURFACE_CONTAINER)
                                                    .text_color(C::ON_SURFACE_VARIANT)
                                                    .text_xs()
                                                    .child(format!("{dl_count}")),
                                            )
                                        })
                                })),
                        ),
                )
                .child(
                    div()
                        .p(px(12.))
                        .rounded(px(18.))
                        .bg(C::SURFACE_CONTAINER)
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            MaterialSwitch::new("local-mix-switch", "Local Mix")
                                .show_label(true)
                                .checked(app.local_mix.enabled)
                                .on_change(cx.listener(|this, on: &bool, _, cx| {
                                    this.local_mix.enabled = *on;
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("recurrence-pill")
                                .px(px(12.0 + 6.0 * app.spring_val("recurrence-pill")))
                                .py(px(8.))
                                .rounded(px((22.0 - 11.0 * app.spring_val("recurrence-pill")).clamp(10.0, 22.0)))
                                .bg(C::SURFACE_CONTAINER_HIGH)
                                .hover(|st| st.bg(C::SURFACE_BRIGHT))
                                .text_color(C::ON_SURFACE_VARIANT)
                                .text_xs()
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.press_btn("recurrence-pill");
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.local_mix.recurrence = match this.local_mix.recurrence {
                                        LocalMixRecurrence::PlayOncePerSession => LocalMixRecurrence::SmartRecurrence,
                                        _ => LocalMixRecurrence::PlayOncePerSession,
                                    };
                                    this.release_btn("recurrence-pill");
                                    cx.notify();
                                }))
                                .child(match app.local_mix.recurrence {
                                    LocalMixRecurrence::PlayOncePerSession => "Play Once",
                                    _ => "Smart Repeat",
                                }),
                        ),
                ),
        )
}
