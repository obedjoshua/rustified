pub mod scanner;

use anyhow::Result;
use async_trait::async_trait;
use core_engine::{AudioSource, MusicProvider, ResolvedStream, UnifiedTrack};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

pub struct LocalVaultProvider {
    roots: Vec<PathBuf>,
    index: RwLock<Vec<UnifiedTrack>>,
}

impl LocalVaultProvider {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        let provider = Self {
            roots,
            index: RwLock::new(Vec::new()),
        };
        provider.rescan();
        provider
    }

    pub fn rescan(&self) -> usize {
        let mut all = Vec::new();
        for root in &self.roots {
            if root.exists() {
                all.extend(scanner::scan_directory(root));
            }
        }
        let count = all.len();
        if let Ok(mut guard) = self.index.write() {
            *guard = all;
        }
        count
    }

    pub fn all_tracks(&self) -> Vec<UnifiedTrack> {
        self.index.read().map(|g| g.clone()).unwrap_or_default()
    }
}

#[async_trait]
impl MusicProvider for LocalVaultProvider {
    fn source_kind(&self) -> AudioSource {
        AudioSource::LocalVault
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<UnifiedTrack>> {
        let q = query.to_ascii_lowercase();
        let guard = self.index.read().unwrap();
        let results = guard
            .iter()
            .filter(|t| {
                q.is_empty()
                    || t.title.to_ascii_lowercase().contains(&q)
                    || t.artist.to_ascii_lowercase().contains(&q)
                    || t.album
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains(&q)
            })
            .take(limit)
            .cloned()
            .collect();
        Ok(results)
    }

    async fn resolve_stream(&self, track: &UnifiedTrack) -> Result<ResolvedStream> {
        Ok(ResolvedStream::LocalPath(PathBuf::from(&track.stream_uri)))
    }

    async fn get_related(&self, track: &UnifiedTrack, limit: usize) -> Result<Vec<UnifiedTrack>> {
        let guard = self.index.read().unwrap();
        let results = guard
            .iter()
            .filter(|t| t.id != track.id && t.artist.eq_ignore_ascii_case(&track.artist))
            .take(limit)
            .cloned()
            .collect();
        Ok(results)
    }
}

pub fn default_music_dir() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|h| Path::new(&h).join("Music"))
        .filter(|p| p.exists())
}
