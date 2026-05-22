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
}

impl FilesystemsConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.default, &["FILESYSTEM_DISK"]);
        super::super::apply_string(&mut self.disks.s3.key, &["AWS_ACCESS_KEY_ID"]);
        super::super::apply_string(&mut self.disks.s3.secret, &["AWS_SECRET_ACCESS_KEY"]);
        super::super::apply_string(&mut self.disks.s3.region, &["AWS_DEFAULT_REGION"]);
        super::super::apply_string(&mut self.disks.s3.bucket, &["AWS_BUCKET"]);
        super::super::apply_string(&mut self.disks.s3.endpoint, &["AWS_ENDPOINT"]);
    }
}
