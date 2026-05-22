use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct ServicesConfig {
    #[validate(nested)]
    pub resend: ResendServiceConfig,
    #[validate(nested)]
    pub s3: S3ServiceConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct ResendServiceConfig {
    pub key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct S3ServiceConfig {
    pub endpoint: String,
    pub region: String,
}

impl ServicesConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.resend.key, &["RESEND_API_KEY"]);
        apply_env(&mut self.s3.endpoint, &["AWS_ENDPOINT"]);
        apply_env(&mut self.s3.region, &["AWS_DEFAULT_REGION"]);
    }
}
