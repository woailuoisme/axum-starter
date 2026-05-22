use super::contracts::{Filesystem, StorageError};
use super::manager::get_manager;

/// Storage facade - provides a convenient static API for file operations
///
/// # Examples
///
/// ```ignore
/// // Use default disk
/// Storage::put("avatars/user.jpg", image_data).await?;
/// let content = Storage::get("avatars/user.jpg").await?;
/// let url = Storage::url("avatars/user.jpg").await?;
///
/// // Use specific disk
/// let s3 = Storage::disk("s3")?;
/// s3.put("backups/data.json", json_data).await?;
/// ```
pub struct Storage;

impl Storage {
    /// Get a filesystem instance by disk name
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let s3 = Storage::disk("s3")?;
    /// let r2 = Storage::disk("r2")?;
    /// let garage = Storage::disk("garage")?;
    /// ```
    pub fn disk(name: &str) -> Result<Box<dyn Filesystem>, StorageError> {
        use super::contracts::StorageManager;
        get_manager().disk(name)
    }

    /// Get the contents of a file from the default disk
    pub async fn get(path: &str) -> Result<Vec<u8>, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.get(path).await
    }

    /// Store a file on the default disk
    pub async fn put(path: &str, contents: &[u8]) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.put(path, contents).await
    }

    /// Delete a file from the default disk
    pub async fn delete(path: &str) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.delete(path).await
    }

    /// Check if a file exists on the default disk
    pub async fn exists(path: &str) -> Result<bool, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.exists(path).await
    }

    /// Get the URL for a file on the default disk
    pub async fn url(path: &str) -> Result<String, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.url(path).await
    }

    /// Get the size of a file on the default disk
    pub async fn size(path: &str) -> Result<u64, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.size(path).await
    }

    /// Copy a file on the default disk
    pub async fn copy(from: &str, to: &str) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.copy(from, to).await
    }

    /// Move a file on the default disk
    pub async fn r#move(from: &str, to: &str) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.r#move(from, to).await
    }

    /// List all files in a directory on the default disk
    pub async fn files(directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.files(directory).await
    }

    /// List all files in a directory recursively on the default disk
    pub async fn all_files(directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.all_files(directory).await
    }

    /// List all directories in a directory on the default disk
    pub async fn directories(directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.directories(directory).await
    }

    /// List all directories in a directory recursively on the default disk
    pub async fn all_directories(directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        use super::contracts::StorageManager;
        get_manager()
            .default_disk()?
            .all_directories(directory)
            .await
    }

    /// Create a directory on the default disk
    pub async fn make_directory(path: &str) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.make_directory(path).await
    }

    /// Delete a directory on the default disk
    pub async fn delete_directory(path: &str) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.delete_directory(path).await
    }

    /// Append content to a file on the default disk
    pub async fn append(path: &str, contents: &[u8]) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.append(path, contents).await
    }

    /// Prepend content to a file on the default disk
    pub async fn prepend(path: &str, contents: &[u8]) -> Result<(), StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.prepend(path, contents).await
    }

    /// Get the last modified time of a file on the default disk
    pub async fn last_modified(path: &str) -> Result<u64, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.last_modified(path).await
    }

    /// Get the MIME type of a file on the default disk
    pub async fn mime_type(path: &str) -> Result<String, StorageError> {
        use super::contracts::StorageManager;
        get_manager().default_disk()?.mime_type(path).await
    }

    /// Generate a temporary URL for a file on the default disk
    pub async fn temporary_url(
        path: &str,
        expires_in_seconds: u32,
    ) -> Result<String, StorageError> {
        use super::contracts::StorageManager;
        get_manager()
            .default_disk()?
            .temporary_url(path, expires_in_seconds)
            .await
    }
}
