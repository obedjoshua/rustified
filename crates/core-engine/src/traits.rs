use crate::models::{AudioSource, UnifiedTrack};
use anyhow::Result;
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub enum ResolvedStream {
    DirectUrl { url: String, mime_type: Option<String> },
    LocalPath(std::path::PathBuf),
}

#[async_trait]
pub trait MusicProvider: Send + Sync {
    fn source_kind(&self) -> AudioSource;

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<UnifiedTrack>>;

    async fn resolve_stream(&self, track: &UnifiedTrack) -> Result<ResolvedStream>;

    async fn get_related(&self, track: &UnifiedTrack, limit: usize) -> Result<Vec<UnifiedTrack>>;
}
