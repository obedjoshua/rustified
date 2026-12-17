use crate::caelestia_theme::CaelestiaPalette as C;
use crate::{FilterChip, NavTab, PulseDeckApp};
use core_engine::UnifiedTrack;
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

fn render_track_row(
    app: &PulseDeckApp,
    entity: Entity<PulseDeckApp>,
    idx: usize,
    track: UnifiedTrack,
) -> impl IntoElement {
    let active = app
        .now_playing
        .as_ref()
        .map(|t| t.id == track.id)
        .unwrap_or(false);
    let is_downloaded = app.downloaded_ids.contains(&track.id) || !track.stream_uri.starts_with("ytm:");
    let dl_progress = app
        .downloading_ids
        .get(&track.id)
        .map(|started| (started.elapsed().as_secs_f32() / 1.6).clamp(0.05, 1.0));

    let row_id = ("track-row", idx);
    let dl_btn_id = ("dl-track", idx);
    let track_for_play = track.clone();
    let track_id_for_dl = track.id.clone();

    div()
        .id(row_id)
        .px(px(14.))
        .py(px(10.))
        .rounded(px(16.))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_between()
        .bg(if active { C::SECONDARY_CONTAINER } else { C::SURFACE })
        .hover(|s| s.bg(if active { C::SECONDARY_CONTAINER } else { C::SURFACE_CONTAINER }))
        .on_click({
            let entity = entity.clone();
            move |_, _, cx| {
                let t = track_for_play.clone();
                let _ = entity.update(cx, |this, cx| {
                    this.play_track(t);
                    cx.notify();
                });
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(38.))
                        .h(px(38.))
                        .rounded(px(10.))
                        .bg(if active { C::PRIMARY } else { C::SURFACE_CONTAINER_HIGH })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mat_icon(
                            if active && app.is_playing { "graphic_eq" } else { "music_note" },
                            true,
                            18.0,
                            if active { C::ON_PRIMARY } else { C::PRIMARY },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(C::ON_SURFACE)
                                .child(track.title.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child(track.artist.clone()),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .when_some(dl_progress, |el, pct| {
                    el.child(
                        div()
                            .w(px(64.))
                            .h(px(6.))
                            .rounded(px(999.))
                            .bg(C::SURFACE_CONTAINER_HIGHEST)
                            .child(
                                div()
                                    .w(relative(pct))
                                    .h_full()
                                    .rounded(px(999.))
                                    .bg(C::PRIMARY),
                            ),
                    )
                })
                .when(dl_progress.is_none(), |el| {
                    el.child(
                        div()
                            .id(dl_btn_id)
                            .w(px(34.))
                            .h(px(34.))
                            .rounded(px(999.))
                            .cursor_pointer()
                            .bg(if is_downloaded {
                                C::PRIMARY_CONTAINER
                            } else {
                                C::SURFACE_CONTAINER_HIGH
                            })
                            .hover(|s| s.bg(C::SURFACE_BRIGHT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click({
                                let entity = entity.clone();
                                move |_, _, cx| {
                                    let id = track_id_for_dl.clone();
                                    let _ = entity.update(cx, |this, cx| {
                                        this.start_offline_download(id);
                                        cx.notify();
                                    });
                                }
                            })
                            .child(mat_icon(
                                if is_downloaded { "download_done" } else { "download" },
                                is_downloaded,
                                18.0,
                                if is_downloaded {
                                    C::ON_PRIMARY_CONTAINER
                                } else {
                                    C::ON_SURFACE_VARIANT
                                },
                            )),
                    )
                }),
        )
}

pub fn render_center(app: &PulseDeckApp, cx: &mut Context<PulseDeckApp>) -> impl IntoElement {
    let chips = [
        (FilterChip::All, "All"),
        (FilterChip::HiRes, "Lossless"),
        (FilterChip::AiMixes, "Mixes"),
        (FilterChip::Radio, "Radio"),
    ];

    let quick_cards = [
        ("Daily Mix 1", "Personalized", NavTab::AiRadio),
        ("Explore Catalog", "Stream & Save", NavTab::Explore),
        ("Local Library", "Your Vault", NavTab::LocalVault),
        ("Offline Downloads", "Saved Tracks", NavTab::Downloads),
    ];

    let page_tracks: Vec<UnifiedTrack> = match app.active_tab {
        NavTab::Home => app.all_playable_tracks(),
        NavTab::Explore => app.catalog_tracks.clone(),
        NavTab::LocalVault => app.tracks.clone(),
        NavTab::AiRadio => app.all_playable_tracks().into_iter().rev().collect(),
        NavTab::Downloads => app
            .all_playable_tracks()
            .into_iter()
            .filter(|t| {
                app.downloaded_ids.contains(&t.id)
                    || app.downloading_ids.contains_key(&t.id)
                    || !t.stream_uri.starts_with("ytm:")
            })
            .collect(),
    };

    let (hero_title, hero_sub) = match app.active_tab {
        NavTab::Home => ("Made For You", "Streaming & local vault blend"),
        NavTab::Explore => ("Explore & Save Offline", "Click download on any track for offline playback"),
        NavTab::LocalVault => ("Local Library", "Indexed from ~/Music"),
        NavTab::AiRadio => ("AI Mixes", "Harmonic non-recurring rotation"),
        NavTab::Downloads => ("Offline Downloads", "Available anywhere without a connection"),
    };

    let page_t = app.page_transition();
    let dir = if (app.active_tab as u8) >= (app.prev_tab as u8) { 1.0 } else { -1.0 };
    let slide_px = dir * 10.0 * (1.0 - page_t);
    let page_opacity = (0.15 + 0.85 * page_t).clamp(0.0, 1.0);

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .p(px(22.))
        .flex()
        .flex_col()
        .gap(px(18.))
        .bg(C::SURFACE)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_1()
                        .px(px(18.))
                        .py(px(11.))
                        .rounded(px(999.))
                        .bg(C::SURFACE_CONTAINER_HIGH)
                        .hover(|s| s.bg(C::SURFACE_BRIGHT))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .text_sm()
                        .text_color(C::ON_SURFACE_VARIANT)
                        .child(mat_icon("search", false, 18.0, C::ON_SURFACE_VARIANT))
                        .child("Search"),
                )
                .child(
                    div()
                        .id("rescan-btn")
                        .px(px(16.0 + 8.0 * app.spring_val("rescan-btn")))
                        .py(px(11.))
                        .rounded(px((22.0 - 12.0 * app.spring_val("rescan-btn")).clamp(8.0, 22.0)))
                        .bg(C::SURFACE_CONTAINER_HIGH)
                        .hover(|s| s.bg(C::SURFACE_BRIGHT))
                        .text_color(C::PRIMARY)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("rescan-btn");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.rescan_vault();
                            this.release_btn("rescan-btn");
                            cx.notify();
                        }))
                        .child("Refresh"),
                ),
        )
        .when(app.active_tab == NavTab::Home, |el| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(chips.into_iter().map(|(chip, label)| {
                        let active = app.active_chip == chip;
                        let hold = app.spring_val(label);
                        div()
                            .id(label)
                            .px(px(16.0 + 9.0 * hold))
                            .py(px(7.))
                            .rounded(px((22.0 - 13.0 * hold).clamp(8.0, 24.0)))
                            .cursor_pointer()
                            .bg(if active { C::PRIMARY } else { C::SURFACE_CONTAINER })
                            .hover(|s| s.bg(if active { C::PRIMARY } else { C::SURFACE_CONTAINER_HIGH }))
                            .text_color(if active { C::ON_PRIMARY } else { C::ON_SURFACE })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.press_btn(label);
                                cx.notify();
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.active_chip = chip;
                                this.release_btn(label);
                                cx.notify();
                            }))
                            .child(label)
                    })),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(18.))
                .mt(px(slide_px))
                .opacity(page_opacity)
                .child(
                    div()
                        .p(px(22.))
                        .rounded(px(24.))
                .bg(C::SURFACE_CONTAINER)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(C::ON_SURFACE)
                                .child(hero_title),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(C::ON_SURFACE_VARIANT)
                                .child(hero_sub),
                        ),
                )
                .child(
                    div()
                        .id("hero-play-mix")
                        .px(px(20.0 + 12.0 * app.spring_val("hero-play-mix")))
                        .py(px(11.))
                        .rounded(px((22.0 - 13.0 * app.spring_val("hero-play-mix")).clamp(8.0, 24.0)))
                        .cursor_pointer()
                        .bg(C::PRIMARY)
                        .hover(|s| s.bg(C::ON_PRIMARY_CONTAINER))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_color(C::ON_PRIMARY)
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.press_btn("hero-play-mix");
                            cx.notify();
                        }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.release_btn("hero-play-mix");
                            if let Some(first) = this.all_playable_tracks().into_iter().next() {
                                this.play_track(first);
                            }
                            cx.notify();
                        }))
                        .child(mat_icon("play_arrow", true, 18.0, C::ON_PRIMARY))
                        .child("Play"),
                ),
        )
        .when(app.active_tab == NavTab::Home, |el| {
            el.child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.))
                    .children(quick_cards.into_iter().enumerate().map(|(i, (title, sub, target_tab))| {
                        div()
                            .id(("quick-card", i))
                            .p(px(12.))
                            .rounded(px(18.))
                            .cursor_pointer()
                            .bg(C::SURFACE_CONTAINER)
                            .hover(|s| s.bg(C::SURFACE_CONTAINER_HIGH))
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select_tab(target_tab);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(44.))
                                    .h(px(44.))
                                    .rounded(px(12.))
                                    .bg(C::PRIMARY_CONTAINER)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(mat_icon("album", true, 22.0, C::ON_PRIMARY_CONTAINER)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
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
                                            .child(sub),
                                    ),
                            )
                    })),
            )
        })
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children({
                    let self_entity = cx.entity();
                    page_tracks
                        .into_iter()
                        .take(16)
                        .enumerate()
                        .map(move |(idx, track)| render_track_row(app, self_entity.clone(), idx, track))
                }),
        )
        )
}
