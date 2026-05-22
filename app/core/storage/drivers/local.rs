use crate::core::storage::contracts::{Filesystem, StorageError};
use async_trait::async_trait;
use std::path::{Component, Path, PathBuf};
use tokio::fs;

/// Local filesystem driver
#[derive(Clone, Debug)]
pub struct LocalFilesystem {
    root: PathBuf,
    url_prefix: Option<String>,
}

impl LocalFilesystem {
    /// Create a new local filesystem instance
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, url_prefix: Option<String>) -> Self {
        Self {
            root: root.into(),
            url_prefix,
        }
    }

    /// Resolve a relative path to an absolute path within the root directory
    fn resolve(&self, path: &str) -> Result<PathBuf, StorageError> {
        let relative = Path::new(path);

        // Security: prevent path traversal attacks
        if relative.is_absolute()
            || relative
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(StorageError::InvalidPath(path.to_string()));
        }

        Ok(self.root.join(relative))
    }

    /// Recursively collect all files in a directory
    #[allow(clippy::self_only_used_in_recursion)]
    fn collect_files_recursive<'a>(
        &'a self,
        dir: &'a Path,
        base: &'a Path,
        files: &'a mut Vec<String>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), StorageError>> + Send + 'a>>
    {
        Box::pin(async move {
            let mut entries = fs::read_dir(dir).await?;

            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                let metadata = entry.metadata().await?;

                if metadata.is_file() {
                    if let Ok(relative) = path.strip_prefix(base) {
                        if let Some(path_str) = relative.to_str() {
                            files.push(path_str.to_string());
                        }
                    }
                } else if metadata.is_dir() {
                    self.collect_files_recursive(&path, base, files).await?;
                }
            }

            Ok(())
        })
    }

    /// Recursively collect all directories
    #[allow(clippy::self_only_used_in_recursion)]
    fn collect_dirs_recursive<'a>(
        &'a self,
        dir: &'a Path,
        base: &'a Path,
        dirs: &'a mut Vec<String>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), StorageError>> + Send + 'a>>
    {
        Box::pin(async move {
            let mut entries = fs::read_dir(dir).await?;

            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                let metadata = entry.metadata().await?;

                if metadata.is_dir() {
                    if let Ok(relative) = path.strip_prefix(base) {
                        if let Some(path_str) = relative.to_str() {
                            dirs.push(path_str.to_string());
                        }
                    }
                    self.collect_dirs_recursive(&path, base, dirs).await?;
                }
            }

            Ok(())
        })
    }
}

#[async_trait]
impl Filesystem for LocalFilesystem {
    async fn get(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let resolved = self.resolve(path)?;
        Ok(fs::read(resolved).await?)
    }

    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;

        // Create parent directories if they don't exist
        if let Some(parent) = resolved.parent() {
            fs::create_dir_all(parent).await?;
        }

        fs::write(resolved, contents).await?;
        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;
        if resolved.exists() {
            fs::remove_file(resolved).await?;
        }
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        let resolved = self.resolve(path)?;
        Ok(resolved.exists())
    }

    async fn url(&self, path: &str) -> Result<String, StorageError> {
        let path = path.trim_start_matches('/');
        match &self.url_prefix {
            Some(prefix) => Ok(format!("{}/{path}", prefix.trim_end_matches('/'))),
            None => Ok(self.resolve(path)?.to_string_lossy().to_string()),
        }
    }

    async fn size(&self, path: &str) -> Result<u64, StorageError> {
        let resolved = self.resolve(path)?;
        let metadata = fs::metadata(resolved).await?;
        Ok(metadata.len())
    }

    async fn files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let dir_path = match directory {
            Some(d) => self.resolve(d)?,
            None => self.root.clone(),
        };

        let mut files = Vec::new();
        let mut entries = fs::read_dir(dir_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            let metadata = entry.metadata().await?;
            if metadata.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    files.push(name.to_string());
                }
            }
        }

        Ok(files)
    }

    async fn all_files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let dir_path = match directory {
            Some(d) => self.resolve(d)?,
            None => self.root.clone(),
        };

        let mut files = Vec::new();
        self.collect_files_recursive(&dir_path, &dir_path, &mut files)
            .await?;
        Ok(files)
    }

    async fn directories(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let dir_path = match directory {
            Some(d) => self.resolve(d)?,
            None => self.root.clone(),
        };

        let mut dirs = Vec::new();
        let mut entries = fs::read_dir(dir_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            let metadata = entry.metadata().await?;
            if metadata.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    dirs.push(name.to_string());
                }
            }
        }

        Ok(dirs)
    }

    async fn all_directories(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let dir_path = match directory {
            Some(d) => self.resolve(d)?,
            None => self.root.clone(),
        };

        let mut dirs = Vec::new();
        self.collect_dirs_recursive(&dir_path, &dir_path, &mut dirs)
            .await?;
        Ok(dirs)
    }

    async fn make_directory(&self, path: &str) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;
        fs::create_dir_all(resolved).await?;
        Ok(())
    }

    async fn delete_directory(&self, path: &str) -> Result<(), StorageError> {
        let resolved = self.resolve(path)?;
        if resolved.exists() {
            fs::remove_dir_all(resolved).await?;
        }
        Ok(())
    }

    async fn last_modified(&self, path: &str) -> Result<u64, StorageError> {
        let resolved = self.resolve(path)?;
        let metadata = fs::metadata(resolved).await?;
        let modified = metadata.modified()?;
        let duration = modified
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| StorageError::Io(std::io::Error::other(e)))?;
        Ok(duration.as_secs())
    }

    async fn temporary_url(
        &self,
        path: &str,
        _expires_in_seconds: u32,
    ) -> Result<String, StorageError> {
        // Local filesystem doesn't support temporary URLs, just return the regular URL
        self.url(path).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn writes_reads_and_deletes_local_files() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        storage
            .put("avatars/user.txt", b"hello")
            .await
            .expect("file put");

        assert_eq!(
            storage.get("avatars/user.txt").await.expect("file read"),
            b"hello".to_vec()
        );
        assert!(storage
            .exists("avatars/user.txt")
            .await
            .expect("file exists"));

        let size = storage.size("avatars/user.txt").await.expect("file size");
        assert_eq!(size, 5);

        storage
            .delete("avatars/user.txt")
            .await
            .expect("file deleted");
        assert!(!storage
            .exists("avatars/user.txt")
            .await
            .expect("file missing"));

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }

    #[tokio::test]
    async fn prevents_path_traversal() {
        let root = std::env::temp_dir().join("laxum-storage-security-test");
        let storage = LocalFilesystem::new(root, None);

        assert!(storage.get("../etc/passwd").await.is_err());
        assert!(storage.get("/etc/passwd").await.is_err());
    }

    #[tokio::test]
    async fn copy_and_move_files() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-copy-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        storage.put("original.txt", b"content").await.expect("put");
        storage
            .copy("original.txt", "copied.txt")
            .await
            .expect("copy");

        assert!(storage.exists("original.txt").await.expect("exists"));
        assert!(storage.exists("copied.txt").await.expect("exists"));

        storage
            .r#move("copied.txt", "moved.txt")
            .await
            .expect("move");

        assert!(!storage.exists("copied.txt").await.expect("not exists"));
        assert!(storage.exists("moved.txt").await.expect("exists"));

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }

    #[tokio::test]
    async fn lists_files_and_directories() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-list-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        // Create test structure
        storage.put("file1.txt", b"content1").await.expect("put");
        storage.put("file2.txt", b"content2").await.expect("put");
        storage
            .put("subdir/file3.txt", b"content3")
            .await
            .expect("put");
        storage
            .put("subdir/nested/file4.txt", b"content4")
            .await
            .expect("put");

        // Test files()
        let files = storage.files(None).await.expect("files");
        assert_eq!(files.len(), 2);
        assert!(files.contains(&"file1.txt".to_string()));
        assert!(files.contains(&"file2.txt".to_string()));

        // Test all_files()
        let all_files = storage.all_files(None).await.expect("all_files");
        assert_eq!(all_files.len(), 4);

        // Test directories()
        let dirs = storage.directories(None).await.expect("directories");
        assert_eq!(dirs.len(), 1);
        assert!(dirs.contains(&"subdir".to_string()));

        // Test all_directories()
        let all_dirs = storage
            .all_directories(None)
            .await
            .expect("all_directories");
        assert!(!all_dirs.is_empty());

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }

    #[tokio::test]
    async fn append_and_prepend() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-append-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        storage.put("test.txt", b"middle").await.expect("put");
        storage.append("test.txt", b"-end").await.expect("append");
        storage
            .prepend("test.txt", b"start-")
            .await
            .expect("prepend");

        let content = storage.get("test.txt").await.expect("get");
        assert_eq!(content, b"start-middle-end");

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }

    #[tokio::test]
    async fn gets_last_modified_and_mime_type() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-meta-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        storage.put("test.jpg", b"fake-image").await.expect("put");

        let last_modified = storage
            .last_modified("test.jpg")
            .await
            .expect("last_modified");
        assert!(last_modified > 0);

        let mime = storage.mime_type("test.jpg").await.expect("mime_type");
        assert_eq!(mime, "image/jpeg");

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }

    #[tokio::test]
    async fn manages_directories() {
        let root = std::env::temp_dir().join(format!(
            "laxum-storage-dir-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time after unix epoch")
                .as_nanos()
        ));

        let storage = LocalFilesystem::new(root.clone(), None);

        storage
            .make_directory("testdir/nested")
            .await
            .expect("make_directory");
        storage
            .put("testdir/file.txt", b"content")
            .await
            .expect("put");

        assert!(storage.exists("testdir/file.txt").await.expect("exists"));

        storage
            .delete_directory("testdir")
            .await
            .expect("delete_directory");

        assert!(!storage
            .exists("testdir/file.txt")
            .await
            .expect("not exists"));

        tokio::fs::remove_dir_all(root)
            .await
            .expect("temp dir removed");
    }
}
