use crate::configs::config;
use crate::core::storage::contracts::{Filesystem, StorageError, StorageManager};
use crate::core::storage::drivers::{LocalFilesystem, S3Filesystem};
use std::sync::OnceLock;

static STORAGE_MANAGER: OnceLock<ConfiguredStorageManager> = OnceLock::new();

/// Get the global storage manager instance
pub fn get_manager() -> &'static ConfiguredStorageManager {
    STORAGE_MANAGER.get_or_init(ConfiguredStorageManager::new)
}

/// Storage manager implementation that reads from application config
pub struct ConfiguredStorageManager;

impl ConfiguredStorageManager {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Default for ConfiguredStorageManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageManager for ConfiguredStorageManager {
    fn disk(&self, name: &str) -> Result<Box<dyn Filesystem>, StorageError> {
        let config = config();

        match name {
            "local" => {
                let disk_config = &config.filesystems.disks.local;
                Ok(Box::new(LocalFilesystem::new(
                    disk_config.root.clone(),
                    None,
                )))
            },
            "public" => {
                let disk_config = &config.filesystems.disks.public;
                Ok(Box::new(LocalFilesystem::new(
                    disk_config.root.clone(),
                    Some(disk_config.url.clone()),
                )))
            },
            "s3" => {
                let disk_config = &config.filesystems.disks.s3;

                if disk_config.key.is_empty() || disk_config.secret.is_empty() {
                    return Err(StorageError::Config(
                        "S3 credentials not configured".to_string(),
                    ));
                }

                if disk_config.bucket.is_empty() {
                    return Err(StorageError::Config("S3 bucket not configured".to_string()));
                }

                let endpoint = if disk_config.endpoint.is_empty() {
                    None
                } else {
                    Some(disk_config.endpoint.clone())
                };

                let filesystem = S3Filesystem::new(
                    disk_config.key.clone(),
                    disk_config.secret.clone(),
                    disk_config.region.clone(),
                    disk_config.bucket.clone(),
                    endpoint,
                    disk_config.url.clone(),
                )?;

                Ok(Box::new(filesystem))
            },
            "r2" => {
                let disk_config = &config.filesystems.disks.r2;

                if disk_config.key.is_empty() || disk_config.secret.is_empty() {
                    return Err(StorageError::Config(
                        "R2 credentials not configured".to_string(),
                    ));
                }

                if disk_config.account_id.is_empty() {
                    return Err(StorageError::Config(
                        "R2 account_id not configured".to_string(),
                    ));
                }

                if disk_config.bucket.is_empty() {
                    return Err(StorageError::Config("R2 bucket not configured".to_string()));
                }

                let filesystem = S3Filesystem::cloudflare_r2(
                    disk_config.key.clone(),
                    disk_config.secret.clone(),
                    disk_config.account_id.clone(),
                    disk_config.bucket.clone(),
                    disk_config.url.clone(),
                )?;

                Ok(Box::new(filesystem))
            },
            "garage" => {
                let disk_config = &config.filesystems.disks.garage;

                if disk_config.key.is_empty() || disk_config.secret.is_empty() {
                    return Err(StorageError::Config(
                        "Garage credentials not configured".to_string(),
                    ));
                }

                if disk_config.endpoint.is_empty() {
                    return Err(StorageError::Config(
                        "Garage endpoint not configured".to_string(),
                    ));
                }

                if disk_config.bucket.is_empty() {
                    return Err(StorageError::Config(
                        "Garage bucket not configured".to_string(),
                    ));
                }

                let filesystem = S3Filesystem::garage(
                    disk_config.key.clone(),
                    disk_config.secret.clone(),
                    disk_config.endpoint.clone(),
                    disk_config.bucket.clone(),
                )?;

                Ok(Box::new(filesystem))
            },
            _ => Err(StorageError::UnsupportedDisk(name.to_string())),
        }
    }

    fn default_disk(&self) -> Result<Box<dyn Filesystem>, StorageError> {
        let config = config();
        self.disk(&config.filesystems.default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gets_local_disk() {
        let manager = ConfiguredStorageManager::new();
        let result = manager.disk("local");
        assert!(result.is_ok());
    }

    #[test]
    fn gets_public_disk() {
        let manager = ConfiguredStorageManager::new();
        let result = manager.disk("public");
        assert!(result.is_ok());
    }

    #[test]
    fn fails_on_unknown_disk() {
        let manager = ConfiguredStorageManager::new();
        let result = manager.disk("unknown");
        assert!(result.is_err());
    }
}
