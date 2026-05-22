use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ServicesConfig {
    pub resend: ResendServiceConfig,
    pub s3: S3ServiceConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ResendServiceConfig {
    pub key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct S3ServiceConfig {
    pub endpoint: String,
    pub region: String,
}

impl ServicesConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.resend.key, &["RESEND_API_KEY"]);
        super::super::apply_string(&mut self.s3.endpoint, &["AWS_ENDPOINT"]);
        super::super::apply_string(&mut self.s3.region, &["AWS_DEFAULT_REGION"]);
    }
}
