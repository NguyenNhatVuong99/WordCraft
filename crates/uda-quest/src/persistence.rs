use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::domain::ProgressState;

pub const PROGRESS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum ProgressStoreError {
    #[error("could not read progress: {0}")]
    Read(String),
    #[error("could not write progress: {0}")]
    Write(String),
    #[error("unsupported progress schema version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid progress JSON: {0}")]
    InvalidJson(String),
}

pub trait ProgressStore {
    fn load(&self) -> Result<ProgressState, ProgressStoreError>;
    fn save(&self, progress: &ProgressState) -> Result<(), ProgressStoreError>;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ProgressFile {
    schema_version: u32,
    progress: ProgressState,
}

#[derive(Clone, Debug)]
pub struct JsonProgressStore {
    path: PathBuf,
}

impl JsonProgressStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl ProgressStore for JsonProgressStore {
    fn load(&self) -> Result<ProgressState, ProgressStoreError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(ProgressState::default()),
            Err(error) => return Err(ProgressStoreError::Read(error.to_string())),
        };
        let file: ProgressFile = serde_json::from_slice(&bytes).map_err(|error| ProgressStoreError::InvalidJson(error.to_string()))?;
        if file.schema_version != PROGRESS_SCHEMA_VERSION {
            return Err(ProgressStoreError::UnsupportedVersion(file.schema_version));
        }
        Ok(file.progress)
    }

    fn save(&self, progress: &ProgressState) -> Result<(), ProgressStoreError> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(|error| ProgressStoreError::Write(error.to_string()))?;
        let file = ProgressFile { schema_version: PROGRESS_SCHEMA_VERSION, progress: progress.clone() };
        let bytes = serde_json::to_vec_pretty(&file).map_err(|error| ProgressStoreError::Write(error.to_string()))?;
        let temp = self.path.with_extension("tmp");
        fs::write(&temp, bytes).map_err(|error| ProgressStoreError::Write(error.to_string()))?;
        if fs::rename(&temp, &self.path).is_err() {
            fs::remove_file(&self.path).map_err(|error| ProgressStoreError::Write(error.to_string()))?;
            fs::rename(&temp, &self.path).map_err(|error| ProgressStoreError::Write(error.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_empty_progress() {
        let dir = std::env::temp_dir().join(format!("uda-quest-missing-{}", std::process::id()));
        let path = dir.join("progress.json");
        let _ = fs::remove_dir_all(&dir);
        let store = JsonProgressStore::new(path);
        assert_eq!(store.load().unwrap(), ProgressState::default());
    }

    #[test]
    fn round_trip_and_version_validation() {
        let dir = std::env::temp_dir().join(format!("uda-quest-roundtrip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("progress.json");
        let store = JsonProgressStore::new(path);
        let progress = ProgressState::default();
        store.save(&progress).unwrap();
        assert_eq!(store.load().unwrap(), progress);

        fs::write(store.path(), br#"{"schema_version":999,"progress":{"total_xp":0,"achievements":{}}}"#).unwrap();
        assert!(matches!(store.load(), Err(ProgressStoreError::UnsupportedVersion(999))));
        let _ = fs::remove_dir_all(&dir);
    }
}
