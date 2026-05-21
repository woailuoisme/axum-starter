use std::fs;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("unsupported storage disk: {0}")]
    UnsupportedDisk(String),
    #[error("invalid storage path: {0}")]
    InvalidPath(String),
    #[error("storage io error: {0}")]
    Io(#[from] std::io::Error),
}

pub struct LocalFilesystem {
    root: PathBuf,
    url_prefix: Option<String>,
}

impl LocalFilesystem {
    #[must_use]
    pub fn from_default_disk() -> Self {
        let disk = crate::configs::config().filesystems.default.clone();
        Self::from_disk(&disk)
    }

    #[must_use]
    pub fn from_disk(name: &str) -> Self {
        let config = crate::configs::config();
        match name {
            "public" => Self {
                root: PathBuf::from(&config.filesystems.disks.public.root),
                url_prefix: Some(config.filesystems.disks.public.url.clone()),
            },
            _ => Self {
                root: PathBuf::from(&config.filesystems.disks.local.root),
                url_prefix: None,
            },
        }
    }

    fn resolve(&self, path: &str) -> Result<PathBuf, StorageError> {
        let relative = Path::new(path);
        if relative.is_absolute()
            || relative
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(StorageError::InvalidPath(path.to_string()));
        }

        Ok(self.root.join(relative))
    }
}

impl super::contracts::Filesystem for LocalFilesystem {
    fn get(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        Ok(fs::read(self.resolve(path)?)?)
    }

    fn put(&self, path: &str, contents: impl AsRef<[u8]>) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;
        if let Some(parent) = resolved.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(resolved, contents)?;
        Ok(())
    }

    fn delete(&self, path: &str) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;
        if resolved.exists() {
            fs::remove_file(resolved)?;
        }
        Ok(())
    }

    fn exists(&self, path: &str) -> Result<bool, StorageError> {
        Ok(self.resolve(path)?.exists())
    }

    fn url(&self, path: &str) -> Result<String, StorageError> {
        let path = path.trim_start_matches('/');
        match &self.url_prefix {
            Some(prefix) => Ok(format!("{}/{path}", prefix.trim_end_matches('/'))),
            None => Ok(self.resolve(path)?.to_string_lossy().to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::storage::contracts::Filesystem;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn writes_reads_and_deletes_local_files() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));
        let storage = LocalFilesystem {
            root: root.clone(),
            url_prefix: None,
        };

        storage.put("avatars/user.txt", "hello").expect("file put");

        assert_eq!(
            storage.get("avatars/user.txt").expect("file read"),
            b"hello".to_vec()
        );
        assert!(storage.exists("avatars/user.txt").expect("file exists"));

        storage.delete("avatars/user.txt").expect("file deleted");
        assert!(!storage.exists("avatars/user.txt").expect("file missing"));

        fs::remove_dir_all(root).expect("temp dir removed");
    }
}
