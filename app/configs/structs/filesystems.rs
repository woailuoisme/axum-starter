use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct FilesystemsConfig {
    pub default: String,
    pub disks: FilesystemDisksConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct FilesystemDisksConfig {
    pub local: LocalDiskConfig,
    pub public: PublicDiskConfig,
    pub s3: S3DiskConfig,
    pub r2: R2DiskConfig,
    pub garage: GarageDiskConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LocalDiskConfig {
    pub driver: String,
    pub root: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct PublicDiskConfig {
    pub driver: String,
    pub root: String,
    pub url: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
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

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct R2DiskConfig {
    pub driver: String,
    pub key: String,
    pub secret: String,
    pub account_id: String,
    pub bucket: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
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
        super::super::apply_string(&mut self.default, &["FILESYSTEM_DISK"]);

        // S3
        super::super::apply_string(&mut self.disks.s3.key, &["AWS_ACCESS_KEY_ID"]);
        super::super::apply_string(&mut self.disks.s3.secret, &["AWS_SECRET_ACCESS_KEY"]);
        super::super::apply_string(&mut self.disks.s3.region, &["AWS_DEFAULT_REGION"]);
        super::super::apply_string(&mut self.disks.s3.bucket, &["AWS_BUCKET"]);
        super::super::apply_string(&mut self.disks.s3.endpoint, &["AWS_ENDPOINT"]);

        // R2
        super::super::apply_string(&mut self.disks.r2.key, &["R2_ACCESS_KEY_ID"]);
        super::super::apply_string(&mut self.disks.r2.secret, &["R2_SECRET_ACCESS_KEY"]);
        super::super::apply_string(&mut self.disks.r2.account_id, &["R2_ACCOUNT_ID"]);
        super::super::apply_string(&mut self.disks.r2.bucket, &["R2_BUCKET"]);

        // Garage
        super::super::apply_string(&mut self.disks.garage.key, &["GARAGE_ACCESS_KEY_ID"]);
        super::super::apply_string(&mut self.disks.garage.secret, &["GARAGE_SECRET_ACCESS_KEY"]);
        super::super::apply_string(&mut self.disks.garage.endpoint, &["GARAGE_ENDPOINT"]);
        super::super::apply_string(&mut self.disks.garage.bucket, &["GARAGE_BUCKET"]);
    }
}
