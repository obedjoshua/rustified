use core_engine::{AcousticProfile, AudioSource, UnifiedTrack};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::Duration;
use symphonia::core::codecs::CODEC_TYPE_NULL;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, StandardTagKey};
use symphonia::core::probe::Hint;
use walkdir::WalkDir;

const SUPPORTED_EXTS: &[&str] = &["flac", "wav", "mp3", "ogg", "opus", "m4a", "aac"];

pub fn is_supported_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| SUPPORTED_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn scan_directory(root: &Path) -> Vec<UnifiedTrack> {
    let mut tracks = Vec::new();
    for entry in WalkDir::new(root).follow_links(true).into_iter().flatten() {
        let path = entry.path();
        if path.is_file() && is_supported_audio(path) {
            if let Some(track) = probe_track(path) {
                tracks.push(track);
            }
        }
    }
    tracks
}

pub fn probe_track(path: &Path) -> Option<UnifiedTrack> {
    let file = File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .ok()?;

    let mut title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_string();
    let mut artist = "Unknown Artist".to_string();
    let mut album = None;
    let mut isrc = None;

    let mut extract_tags = |meta: &symphonia::core::meta::MetadataRevision| {
        for tag in meta.tags() {
            match tag.std_key {
                Some(StandardTagKey::TrackTitle) => title = tag.value.to_string(),
                Some(StandardTagKey::Artist) | Some(StandardTagKey::AlbumArtist) => {
                    artist = tag.value.to_string()
                }
                Some(StandardTagKey::Album) => album = Some(tag.value.to_string()),
                Some(StandardTagKey::IdentIsrc) => isrc = Some(tag.value.to_string()),
                _ => {}
            }
        }
    };

    if let Some(meta) = probed.format.metadata().current() {
        extract_tags(meta);
    }
    if let Some(container_meta) = probed.metadata.get() {
        if let Some(meta) = container_meta.current() {
            extract_tags(meta);
        }
    }

    let track_info = probed
        .format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)?;

    let params = &track_info.codec_params;
    let sample_rate = params.sample_rate;
    let bit_depth = params.bits_per_sample.map(|b| b as u16);

    let duration = match (params.n_frames, sample_rate) {
        (Some(frames), Some(sr)) if sr > 0 => {
            Duration::from_secs_f64(frames as f64 / sr as f64)
        }
        _ => Duration::ZERO,
    };

    let canonical: PathBuf = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let uri = canonical.to_string_lossy().to_string();

    Some(UnifiedTrack {
        id: format!("local:{uri}"),
        isrc,
        title,
        artist,
        album,
        duration,
        artwork_url: None,
        source: AudioSource::LocalVault,
        stream_uri: uri,
        sample_rate,
        bit_depth,
        acoustic: AcousticProfile {
            bpm: None,
            camelot_key: None,
            integrated_lufs: None,
            energy: None,
        },
    })
}
