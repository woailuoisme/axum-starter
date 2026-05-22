use async_trait::async_trait;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("unsupported storage disk: {0}")]
    UnsupportedDisk(String),
    #[error("invalid storage path: {0}")]
    InvalidPath(String),
    #[error("storage io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("s3 error: {0}")]
    S3(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("operation not supported: {0}")]
    NotSupported(String),
}

/// Filesystem trait - defines the contract for all storage drivers
#[async_trait]
pub trait Filesystem: Send + Sync {
    /// Get the contents of a file
    async fn get(&self, path: &str) -> Result<Vec<u8>, StorageError>;

    /// Store a file
    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), StorageError>;

    /// Delete a file
    async fn delete(&self, path: &str) -> Result<(), StorageError>;

    /// Check if a file exists
    async fn exists(&self, path: &str) -> Result<bool, StorageError>;

    /// Get the URL for a file
    async fn url(&self, path: &str) -> Result<String, StorageError>;

    /// Get the size of a file in bytes
    async fn size(&self, path: &str) -> Result<u64, StorageError> {
        Ok(self.get(path).await?.len() as u64)
    }

    /// Copy a file to a new location
    async fn copy(&self, from: &str, to: &str) -> Result<(), StorageError> {
        let contents = self.get(from).await?;
        self.put(to, &contents).await
    }

    /// Move a file to a new location
    async fn r#move(&self, from: &str, to: &str) -> Result<(), StorageError> {
        self.copy(from, to).await?;
        self.delete(from).await
    }

    /// List all files in a directory
    async fn files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError>;

    /// List all files in a directory recursively
    async fn all_files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError>;

    /// List all directories in a directory
    async fn directories(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError>;

    /// List all directories in a directory recursively
    async fn all_directories(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError>;

    /// Create a directory
    async fn make_directory(&self, path: &str) -> Result<(), StorageError>;

    /// Delete a directory
    async fn delete_directory(&self, path: &str) -> Result<(), StorageError>;

    /// Append content to a file
    async fn append(&self, path: &str, contents: &[u8]) -> Result<(), StorageError> {
        let mut existing = self.get(path).await.unwrap_or_default();
        existing.extend_from_slice(contents);
        self.put(path, &existing).await
    }

    /// Prepend content to a file
    async fn prepend(&self, path: &str, contents: &[u8]) -> Result<(), StorageError> {
        let existing = self.get(path).await.unwrap_or_default();
        let mut new_contents = contents.to_vec();
        new_contents.extend_from_slice(&existing);
        self.put(path, &new_contents).await
    }

    /// Get the last modified time of a file (Unix timestamp)
    async fn last_modified(&self, path: &str) -> Result<u64, StorageError>;

    /// Get the MIME type of a file
    async fn mime_type(&self, path: &str) -> Result<String, StorageError> {
        // Default implementation using file extension
        let path = path.trim_start_matches('/');
        let extension = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let mime = match extension.to_lowercase().as_str() {
            "txt" => "text/plain",
            "html" | "htm" => "text/html",
            "css" => "text/css",
            "js" => "application/javascript",
            "json" => "application/json",
            "xml" => "application/xml",
            "pdf" => "application/pdf",
            "zip" => "application/zip",
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            "webp" => "image/webp",
            "mp4" => "video/mp4",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            _ => "application/octet-stream",
        };

        Ok(mime.to_string())
    }

    /// Generate a temporary URL (presigned URL for S3, regular URL for local)
    async fn temporary_url(
        &self,
        path: &str,
        _expires_in_seconds: u32,
    ) -> Result<String, StorageError> {
        // Default implementation just returns the regular URL
        self.url(path).await
    }
}

/// Storage manager trait - manages multiple filesystem instances
pub trait StorageManager {
    /// Get a filesystem instance by disk name
    fn disk(&self, name: &str) -> Result<Box<dyn Filesystem>, StorageError>;

    /// Get the default filesystem instance
    fn default_disk(&self) -> Result<Box<dyn Filesystem>, StorageError>;
}
