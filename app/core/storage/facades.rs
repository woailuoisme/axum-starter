use super::contracts::Filesystem;
use super::services::{LocalFilesystem, StorageError};

pub struct Storage;

impl Storage {
    #[must_use]
    pub fn disk(name: &str) -> LocalFilesystem {
        LocalFilesystem::from_disk(name)
    }

    pub fn get(path: &str) -> Result<Vec<u8>, StorageError> {
        LocalFilesystem::from_default_disk().get(path)
    }

    pub fn put(path: &str, contents: impl AsRef<[u8]>) -> Result<(), StorageError> {
        LocalFilesystem::from_default_disk().put(path, contents)
    }

    pub fn delete(path: &str) -> Result<(), StorageError> {
        LocalFilesystem::from_default_disk().delete(path)
    }

    pub fn exists(path: &str) -> Result<bool, StorageError> {
        LocalFilesystem::from_default_disk().exists(path)
    }

    pub fn url(path: &str) -> Result<String, StorageError> {
        LocalFilesystem::from_default_disk().url(path)
    }
}
