mod caelestia_theme;
mod ui_center;
mod ui_drawer;
mod ui_player_bar;
mod ui_sidebar;

use caelestia_theme::CaelestiaPalette as C;
use core_engine::{AcousticProfile, AudioSource, LocalLibraryMixConfig, UnifiedTrack};
use dsp_audio::AudioEngine;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    color::themes::{Contrast, ThemeId, ThemeMode},
    icons::Assets,
    theme,
};
use provider_local::{default_music_dir, LocalVaultProvider};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Home,
    Explore,
    LocalVault,
    AiRadio,
    Downloads,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FilterChip {
    All,
    HiRes,
    AiMixes,
    Radio,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DrawerMode {
    Lyrics,
    Queue,
    Equalizer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EqPreset {
    Flat,
    SubBassBoost,
    VocalPresence,
}

impl EqPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::SubBassBoost => "Sub-Bass",
            Self::VocalPresence => "Vocal Air",
        }
    }

    pub fn gains(self) -> [f32; 10] {
        match self {
            Self::Flat => [0.0; 10],
            Self::SubBassBoost => [5.5, 4.0, 2.0, 0.0, -1.0, 0.0, 1.0, 2.0, 2.5, 3.0],
            Self::VocalPresence => [-2.0, -1.0, 0.0, 1.5, 3.0, 4.0, 3.5, 2.0, 1.5, 1.0],
        }
    }
}

#[derive(Clone, Copy)]
pub struct ButtonSpring {
    pub pressed: bool,
    pub changed_at: Instant,
    pub from_value: f32,
}

impl Default for ButtonSpring {
    fn default() -> Self {
        Self {
            pressed: false,
            changed_at: Instant::now() - Duration::from_secs(5),
            from_value: 0.0,
        }
    }
}

impl ButtonSpring {
    pub fn value(&self) -> f32 {
        let target = if self.pressed { 1.0 } else { 0.0 };
        let elapsed = self.changed_at.elapsed().as_secs_f32();
        let duration = 0.78;
        if elapsed >= duration {
            return target;
        }
        let duration = 0.36;
        if elapsed >= duration {
            return target;
        }
        let t = (elapsed / duration).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let bounce = (t * std::f32::consts::PI).sin() * (1.0 - t).powi(2) * 0.06;
        let prog = (eased + bounce).clamp(0.0, 1.0);
        self.from_value + (target - self.from_value) * prog
    }

    pub fn is_animating(&self) -> bool {
        self.changed_at.elapsed().as_secs_f32() < 0.82
    }
}

pub struct PulseDeckApp {
    pub tracks: Vec<UnifiedTrack>,
    pub catalog_tracks: Vec<UnifiedTrack>,
    pub downloaded_ids: HashSet<String>,
    pub downloading_ids: HashMap<String, Instant>,
    pub now_playing: Option<UnifiedTrack>,
    pub audio: Option<AudioEngine>,
    pub local_mix: LocalLibraryMixConfig,
    pub eq_preset: EqPreset,
    pub active_tab: NavTab,
    pub prev_tab: NavTab,
    pub tab_changed_at: Instant,
    pub tab_switch_at: HashMap<&'static str, Instant>,
    pub active_chip: FilterChip,
    pub drawer_mode: DrawerMode,
    pub floating_player_open: bool,
    pub float_pos: Point<Pixels>,
    pub float_dragging: bool,
    pub float_last_pos: Option<Point<Pixels>>,
pub float_size: Size<Pixels>,
pub float_resizing: bool,
    pub prev_drawer_mode: DrawerMode,
    pub drawer_mode_changed_at: Instant,
    pub drawer_open: bool,
    pub is_playing: bool,
    pub shuffle_on: bool,
    pub repeat_on: bool,
    pub volume: f32,
    pub muted: bool,
    pub volume_expanded: bool,
    pub volume_expand_at: Instant,
    pub started_at: Instant,
    pub play_state_at: Instant,
    pub shape_idx: usize,
    pub shape_changed_at: Instant,
    pub springs: HashMap<&'static str, ButtonSpring>,
    provider: LocalVaultProvider,
}

fn demo_streaming_catalog() -> Vec<UnifiedTrack> {
    let items = [
        ("ytm:1", "Midnight Pulse (Warehouse Dub)", "Kiasmos", "Blurred EP", 268, 48000, Some(24)),
        ("ytm:2", "Golden Brown x Wahdon", "Juan", "Single", 163, 44100, Some(16)),
        ("ytm:3", "Velvet Horizon", "ODESZA", "The Last Goodbye", 242, 96000, Some(24)),
        ("ytm:4", "Submerge in Teal", "Jon Hopkins", "Singularity", 315, 96000, Some(24)),
        ("ytm:5", "Aether Drift", "Bicep", "Isles", 254, 48000, Some(24)),
        ("ytm:6", "Glass Reflections", "Rival Consoles", "Now Is", 229, 44100, Some(16)),
    ];
    items
        .into_iter()
        .map(|(id, title, artist, album, secs, sr, bits)| UnifiedTrack {
            id: id.into(),
            isrc: None,
            title: title.into(),
            artist: artist.into(),
            album: Some(album.into()),
            duration: Duration::from_secs(secs),
            artwork_url: None,
            source: AudioSource::YouTubeMusic,
            stream_uri: id.into(),
            sample_rate: Some(sr),
            bit_depth: bits,
            acoustic: AcousticProfile {
                bpm: Some(124.0),
                camelot_key: Some("8A".into()),
                integrated_lufs: Some(-11.5),
                energy: Some(0.78),
            },
        })
        .collect()
}

impl PulseDeckApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let roots = default_music_dir().into_iter().collect::<Vec<_>>();
        let provider = LocalVaultProvider::new(roots);
        let tracks = provider.all_tracks();
        let audio = AudioEngine::new().ok();

        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            let keep_going = this
                .update(cx, |app, cx| {
                    // Complete simulated/queued offline downloads after 1.6s and materialize offline file
                    let finished: Vec<String> = app
                        .downloading_ids
                        .iter()
                        .filter(|(_, started)| started.elapsed().as_secs_f32() >= 1.6)
                        .map(|(id, _)| id.clone())
                        .collect();
                    for id in finished {
                        app.downloading_ids.remove(&id);
                        app.finish_offline_download(&id);
                    }

                    if app.is_playing || app.any_spring_active() || !app.downloading_ids.is_empty() {
                        cx.notify();
                    }
                })
                .is_ok();
            if !keep_going {
                break;
            }
        })
        .detach();

        Self {
            tracks,
            catalog_tracks: demo_streaming_catalog(),
            downloaded_ids: HashSet::new(),
            downloading_ids: HashMap::new(),
            now_playing: None,
            audio,
            local_mix: LocalLibraryMixConfig::default(),
            eq_preset: EqPreset::Flat,
            active_tab: NavTab::Home,
            prev_tab: NavTab::Home,
            tab_changed_at: Instant::now() - Duration::from_secs(5),
            tab_switch_at: HashMap::new(),
            active_chip: FilterChip::All,
            drawer_mode: DrawerMode::Lyrics,
            floating_player_open: false,
            float_pos: point(px(268.0), px(24.0)),
            float_dragging: false,
            float_last_pos: None,
float_size: size(px(460.0), px(520.0)),
float_resizing: false,
            prev_drawer_mode: DrawerMode::Lyrics,
            drawer_mode_changed_at: Instant::now() - Duration::from_secs(5),
            drawer_open: true,
            is_playing: false,
            shuffle_on: false,
            repeat_on: false,
            volume: 0.82,
            muted: false,
            volume_expanded: false,
            volume_expand_at: Instant::now() - Duration::from_secs(5),
            started_at: Instant::now(),
            play_state_at: Instant::now() - Duration::from_secs(5),
            shape_idx: 0,
            shape_changed_at: Instant::now() - Duration::from_secs(5),
            springs: HashMap::new(),
            provider,
        }
    }

    pub fn phase(&self) -> f32 {
        self.started_at.elapsed().as_secs_f32()
    }

    pub fn spring_val(&self, id: &str) -> f32 {
        self.springs.get(id).map(|s| s.value()).unwrap_or(0.0)
    }

    pub fn press_btn(&mut self, id: &'static str) {
        let cur = self.spring_val(id);
        self.springs.insert(
            id,
            ButtonSpring {
                pressed: true,
                changed_at: Instant::now(),
                from_value: cur,
            },
        );
    }

    pub fn release_btn(&mut self, id: &'static str) {
        let cur = self.spring_val(id);
        if self.springs.get(id).map(|s| s.pressed).unwrap_or(false) {
            self.springs.insert(
                id,
                ButtonSpring {
                    pressed: false,
                    changed_at: Instant::now(),
                    from_value: cur,
                },
            );
        }
    }

    pub fn any_spring_active(&self) -> bool {
        self.is_playing || self.play_state_at.elapsed().as_secs_f32() < 1.25 || self.shape_changed_at.elapsed().as_secs_f32() < 0.70
            || self.tab_changed_at.elapsed().as_secs_f32() < 0.75 || self.tab_switch_at.values().any(|t| t.elapsed().as_secs_f32() < 0.46)
            || self.volume_expand_at.elapsed().as_secs_f32() < 0.65
            || self.springs.values().any(|s| s.is_animating())
    }

    pub fn page_transition(&self) -> f32 {
        let elapsed = self.tab_changed_at.elapsed().as_secs_f32();
        let delay = 0.14;
        let duration = 0.36;
        if elapsed <= delay {
            0.0
        } else if elapsed >= delay + duration {
            1.0
        } else {
            let t = ((elapsed - delay) / duration).clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(3)
        }
    }

    pub fn select_tab_with_key(&mut self, tab: NavTab, key: &'static str) {
        if self.active_tab != tab {
            self.prev_tab = self.active_tab;
            self.active_tab = tab;
            self.tab_changed_at = Instant::now();
            self.tab_switch_at.insert(key, Instant::now());
        }
    }

    pub fn select_tab(&mut self, tab: NavTab) {
        self.select_tab_with_key(tab, match tab {
            NavTab::Home => "Home",
            NavTab::Explore => "Explore",
            NavTab::LocalVault => "Library",
            NavTab::AiRadio => "Mixes",
            NavTab::Downloads => "Downloads",
        });
    }

    pub fn tab_anim_progress(&self, key: &str) -> f32 {
        let Some(at) = self.tab_switch_at.get(key) else {
            return 1.0;
        };
        let elapsed = at.elapsed().as_secs_f32();
        let duration = 0.92;
        if elapsed >= duration {
            1.0
        } else {
            let t = (elapsed / duration).clamp(0.0, 1.0);
            // Slow, silky ease-in-out / quintic curve with minimal settle
            let smooth = if t < 0.5 {
                16.0 * t.powi(5)
            } else {
                1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
            };
            let settle = (t * std::f32::consts::PI).sin() * (1.0 - t).powi(3) * 0.015;
            (smooth + settle).clamp(0.0, 1.0)
        }
    }

    pub fn set_drawer_mode_swipe(&mut self, mode: DrawerMode) {
        if self.drawer_mode != mode {
            self.prev_drawer_mode = self.drawer_mode;
            self.drawer_mode = mode;
            self.drawer_mode_changed_at = Instant::now();
        }
    }

    pub fn drawer_swipe_progress(&self) -> f32 {
        let elapsed = self.drawer_mode_changed_at.elapsed().as_secs_f32();
        let duration = 0.36;
        if elapsed >= duration {
            1.0
        } else {
            let t = (elapsed / duration).clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(3)
        }
    }

    pub fn toggle_drawer(&mut self, mode: DrawerMode) {
        if self.drawer_open && self.drawer_mode == mode {
            self.drawer_open = false;
        } else {
            self.drawer_open = true;
            self.set_drawer_mode_swipe(mode);
        }
    }

    pub fn toggle_volume_expand(&mut self) {
        self.volume_expanded = !self.volume_expanded;
        self.volume_expand_at = Instant::now();
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 1.0);
        self.muted = self.volume == 0.0;
        if let Some(engine) = self.audio.as_ref() {
            engine.set_volume(if self.muted { 0.0 } else { self.volume });
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if let Some(engine) = self.audio.as_ref() {
            engine.set_volume(if self.muted { 0.0 } else { self.volume });
        }
    }

    pub fn start_offline_download(&mut self, track_id: String) {
        if !self.downloaded_ids.contains(&track_id) && !self.downloading_ids.contains_key(&track_id) {
            self.downloading_ids.insert(track_id, Instant::now());
        }
    }

    fn finish_offline_download(&mut self, track_id: &str) {
        self.downloaded_ids.insert(track_id.to_string());
        if let Some(track) = self.catalog_tracks.iter_mut().find(|t| t.id == track_id) {
            if let Some(music_dir) = default_music_dir() {
                let dl_dir = music_dir.join("PulseDeck Offline");
                let _ = std::fs::create_dir_all(&dl_dir);
                let safe_name: String = track
                    .title
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '_' })
                    .collect();
                let wav_path = dl_dir.join(format!("{safe_name}.wav"));
                if !wav_path.exists() {
                    let _ = write_offline_ambient_wav(&wav_path, 44100, 12);
                }
                track.stream_uri = wav_path.to_string_lossy().to_string();
            }
        }
    }

    pub fn all_playable_tracks(&self) -> Vec<UnifiedTrack> {
        let mut all = self.tracks.clone();
        all.extend(self.catalog_tracks.clone());
        all
    }

    pub fn cycle_m3_shape(&mut self) {
        // Pseudo-random next shape index (never repeats immediately)
        let nanos = self.started_at.elapsed().subsec_nanos() as usize;
        let step = 1 + (nanos % 5);
        self.shape_idx = (self.shape_idx + step) % 6;
        self.shape_changed_at = Instant::now();
    }

    /// Slow, smooth morph into the random M3 shape and back on a gentle sine-in-out cycle while playing
    pub fn shape_morph_progress(&self) -> f32 {
        let elapsed = self.play_state_at.elapsed().as_secs_f32();
        // Slow, smooth 1.1s transition into shape when playing, and back to rounded square when paused
        let duration = 1.10;
        let p = if elapsed >= duration {
            1.0
        } else {
            let t = (elapsed / duration).clamp(0.0, 1.0);
            // Smooth quintic ease-in-out
            if t < 0.5 {
                16.0 * t.powi(5)
            } else {
                1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
            }
        };
        if self.is_playing {
            p
        } else {
            1.0 - p
        }
    }

    pub fn toggle_play(&mut self) {
        if self.now_playing.is_none() {
            if let Some(first) = self.all_playable_tracks().into_iter().next() {
                self.play_track(first);
                return;
            }
        }
        self.is_playing = !self.is_playing;
        self.play_state_at = Instant::now();
        if self.is_playing {
            self.cycle_m3_shape();
        }
        if let Some(engine) = self.audio.as_ref() {
            engine.set_paused(!self.is_playing);
        }
    }

    pub fn play_next(&mut self) {
        let all = self.all_playable_tracks();
        if all.is_empty() {
            return;
        }
        let idx = self
            .now_playing
            .as_ref()
            .and_then(|cur| all.iter().position(|t| t.id == cur.id))
            .map(|i| (i + 1) % all.len())
            .unwrap_or(0);
        self.play_track(all[idx].clone());
    }

    pub fn play_prev(&mut self) {
        let all = self.all_playable_tracks();
        if all.is_empty() {
            return;
        }
        let idx = self
            .now_playing
            .as_ref()
            .and_then(|cur| all.iter().position(|t| t.id == cur.id))
            .map(|i| if i == 0 { all.len() - 1 } else { i - 1 })
            .unwrap_or(0);
        self.play_track(all[idx].clone());
    }

    pub fn rescan_vault(&mut self) {
        self.provider.rescan();
        self.tracks = self.provider.all_tracks();
    }

    pub fn play_track(&mut self, mut track: UnifiedTrack) {
        // If this is a catalog track that hasn't been downloaded yet, synthesize a local preview WAV in /tmp so audio always plays!
        if track.stream_uri.starts_with("ytm:") {
            let tmp_path = std::env::temp_dir().join(format!(
                "pulsedeck_preview_{}.wav",
                track.id.replace(':', "_")
            ));
            if !tmp_path.exists() {
                let _ = write_offline_ambient_wav(&tmp_path, 44100, 15);
            }
            track.stream_uri = tmp_path.to_string_lossy().to_string();
        }

        if let Some(engine) = self.audio.as_mut() {
            engine.set_eq_gains(self.eq_preset.gains());
            engine.set_volume(if self.muted { 0.0 } else { self.volume });
            if engine
                .play_local_file(PathBuf::from(&track.stream_uri))
                .is_ok()
            {
                self.now_playing = Some(track);
                self.is_playing = true;
                self.play_state_at = Instant::now();
                self.cycle_m3_shape();
            }
        }
    }

    pub fn apply_eq(&mut self, preset: EqPreset) {
        self.eq_preset = preset;
        if let Some(engine) = self.audio.as_ref() {
            engine.set_eq_gains(preset.gains());
        }
    }
}

/// Generates a warm harmonic ambient chord WAV file for instant offline/preview playback
fn write_offline_ambient_wav(path: &std::path::Path, sample_rate: u32, secs: u32) -> std::io::Result<()> {
    let num_samples = sample_rate * secs;
    let data_size = num_samples * 4; // 16-bit stereo
    let mut buf = Vec::with_capacity(44 + data_size as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_size).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_size.to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let env = (t * 2.0).min(1.0) * ((secs as f32 - t) * 2.0).clamp(0.0, 1.0);
        // Warm Fmaj9 ambient pad (174.6Hz, 220Hz, 261.6Hz, 329.6Hz, 392Hz)
        let l = ((174.61 * t * std::f32::consts::TAU).sin() * 0.22
            + (261.63 * t * std::f32::consts::TAU).sin() * 0.16
            + (392.00 * t * std::f32::consts::TAU).sin() * 0.12)
            * env;
        let r = ((220.00 * t * std::f32::consts::TAU).sin() * 0.20
            + (329.63 * t * std::f32::consts::TAU).sin() * 0.16
            + (392.00 * t * std::f32::consts::TAU).sin() * 0.12)
            * env;
        buf.extend_from_slice(&((l * 16000.0) as i16).to_le_bytes());
        buf.extend_from_slice(&((r * 16000.0) as i16).to_le_bytes());
    }
    std::fs::write(path, buf)
}

impl Render for PulseDeckApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("Google Sans Flex")
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if this.float_dragging || this.float_resizing {
                    if let Some(last) = this.float_last_pos {
                        let dx = ev.position.x - last.x;
                        let dy = ev.position.y - last.y;
                        this.float_pos.x = (this.float_pos.x + dx).clamp(px(16.0), px(920.0));
                        this.float_pos.y = (this.float_pos.y + dy).clamp(px(16.0), px(420.0));
                        cx.notify();
                    }
                    this.float_last_pos = Some(ev.position);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let mut changed = false;
                    if this.float_dragging || this.float_resizing {
                        this.float_dragging = false;
                        this.float_resizing = false;
                        this.float_last_pos = None;
                        changed = true;
                    }
                    let keys: Vec<&'static str> = this
.springs
.iter()
.filter(|(_, s)| s.pressed)
.map(|(k, _)| *k)
.collect();
if !keys.is_empty() {
for k in keys {
this.release_btn(k);
}
changed = true;
}
if changed {
cx.notify();
}
}),
)
            .bg(C::SURFACE)
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let keys: Vec<&'static str> = this
                        .springs
                        .iter()
                        .filter(|(_, s)| s.pressed)
                        .map(|(k, _)| *k)
                        .collect();
                    if !keys.is_empty() {
                        for k in keys {
                            this.release_btn(k);
                        }
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .flex()
                    .flex_row()
                    .child(ui_sidebar::render_sidebar(self, cx))
                    .child(ui_center::render_center(self, cx))
                    .when(self.drawer_open, |el| {
                        el.child(ui_drawer::render_right_panel(self, cx))
                    })
                    .when(self.floating_player_open, |el| {
                        el.child(ui_drawer::render_floating_player(self, cx))
                    }),
            )
            .child(ui_player_bar::render_player_bar(self, cx))
    }
}

fn load_caelestia_font(cx: &mut App) {
    let font_path = std::env::var("HOME")
        .map(|h| {
            PathBuf::from(h).join(
                "Projects/cykler-caelestia/assets/google-sans-flex/GoogleSansFlex-VariableFont_GRAD,ROND,opsz,slnt,wdth,wght.ttf",
            )
        })
        .ok();
    if let Some(path) = font_path {
        if let Ok(bytes) = std::fs::read(path) {
            let _ = cx.text_system().add_fonts(vec![bytes.into()]);
        }
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(Assets::new())
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit_material::init(cx);
            load_caelestia_font(cx);

            let scheme = ThemeId::Baseline.scheme(ThemeMode::Dark, Contrast::Standard);
            theme::init_component_theme(scheme, 1.0, cx);

            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|cx| PulseDeckApp::new(cx))
            })
            .expect("failed to open PulseDeck window");
        });
}
