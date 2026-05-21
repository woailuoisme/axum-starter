use super::services::StorageError;

pub trait Filesystem {
    fn get(&self, path: &str) -> Result<Vec<u8>, StorageError>;
    fn put(&self, path: &str, contents: impl AsRef<[u8]>) -> Result<(), StorageError>;
    fn delete(&self, path: &str) -> Result<(), StorageError>;
    fn exists(&self, path: &str) -> Result<bool, StorageError>;
    fn url(&self, path: &str) -> Result<String, StorageError>;
}
