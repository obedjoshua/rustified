use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioSource {
    YouTubeMusic,
    OpenSubsonic { server_id: String },
    LocalVault,
    InternetRadio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcousticProfile {
    pub bpm: Option<f32>,
    pub camelot_key: Option<String>, // e.g. "8A", "11B"
    pub integrated_lufs: Option<f32>,
    pub energy: Option<f32>,          // 0.0..=1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedTrack {
    pub id: String,
    pub isrc: Option<String>,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration: Duration,
    pub artwork_url: Option<String>,
    pub source: AudioSource,
    pub stream_uri: String,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u16>,
    pub acoustic: AcousticProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalMixRecurrence {
    PlayOncePerSession,
    CooldownDays(u32),
    SmartRecurrence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalLibraryMixConfig {
    pub enabled: bool,
    pub recurrence: LocalMixRecurrence,
}

impl Default for LocalLibraryMixConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            recurrence: LocalMixRecurrence::PlayOncePerSession,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalStemFiles {
    pub vocals: PathBuf,
    pub drums: PathBuf,
    pub bass: PathBuf,
    pub melody: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackStatus {
    Stopped,
    Buffering,
    Playing,
    Paused,
}
