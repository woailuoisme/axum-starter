use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct FilesystemsConfig {
    pub default: String,
    #[validate(nested)]
    pub disks: FilesystemDisksConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct FilesystemDisksConfig {
    #[validate(nested)]
    pub local: LocalDiskConfig,
    #[validate(nested)]
    pub public: PublicDiskConfig,
    #[validate(nested)]
    pub s3: S3DiskConfig,
    #[validate(nested)]
    pub r2: R2DiskConfig,
    #[validate(nested)]
    pub garage: GarageDiskConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct LocalDiskConfig {
    pub driver: String,
    pub root: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct PublicDiskConfig {
    pub driver: String,
    pub root: String,
    pub url: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct S3DiskConfig {
    pub driver: String,
    pub key: String,
    pub secret: String,
    pub region: String,
    pub bucket: String,
    pub endpoint: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct R2DiskConfig {
    pub driver: String,
    pub key: String,
    pub secret: String,
    pub account_id: String,
    pub bucket: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct GarageDiskConfig {
    pub driver: String,
    pub key: String,
    pub secret: String,
    pub endpoint: String,
    pub bucket: String,
}

impl FilesystemsConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.default, &["FILESYSTEM_DISK"]);

        // S3
        apply_env(&mut self.disks.s3.key, &["AWS_ACCESS_KEY_ID"]);
        apply_env(&mut self.disks.s3.secret, &["AWS_SECRET_ACCESS_KEY"]);
        apply_env(&mut self.disks.s3.region, &["AWS_DEFAULT_REGION"]);
        apply_env(&mut self.disks.s3.bucket, &["AWS_BUCKET"]);
        apply_env(&mut self.disks.s3.endpoint, &["AWS_ENDPOINT"]);

        // R2
        apply_env(&mut self.disks.r2.key, &["R2_ACCESS_KEY_ID"]);
        apply_env(&mut self.disks.r2.secret, &["R2_SECRET_ACCESS_KEY"]);
        apply_env(&mut self.disks.r2.account_id, &["R2_ACCOUNT_ID"]);
        apply_env(&mut self.disks.r2.bucket, &["R2_BUCKET"]);

        // Garage
        apply_env(&mut self.disks.garage.key, &["GARAGE_ACCESS_KEY_ID"]);
        apply_env(&mut self.disks.garage.secret, &["GARAGE_SECRET_ACCESS_KEY"]);
        apply_env(&mut self.disks.garage.endpoint, &["GARAGE_ENDPOINT"]);
        apply_env(&mut self.disks.garage.bucket, &["GARAGE_BUCKET"]);
    }
}
