use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct MailConfig {
    pub mailer: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub encryption: String,
    #[validate(email)]
    pub from_address: String,
    pub from_name: String,
    /// Resend API key — required when `mailer = "resend"`
    pub resend_api_key: String,
}

impl MailConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.mailer, &["MAIL_MAILER"]);
        apply_env(&mut self.host, &["MAIL_HOST", "SMTP_HOST"]);
        apply_env(&mut self.port, &["MAIL_PORT", "SMTP_PORT"]);
        apply_env(&mut self.username, &["MAIL_USERNAME", "SMTP_USERNAME"]);
        apply_env(&mut self.password, &["MAIL_PASSWORD", "SMTP_PASSWORD"]);
        apply_env(&mut self.encryption, &["MAIL_ENCRYPTION"]);
        apply_env(&mut self.from_address, &["MAIL_FROM_ADDRESS", "MAIL_FROM"]);
        apply_env(&mut self.from_name, &["MAIL_FROM_NAME"]);
        apply_env(&mut self.resend_api_key, &["RESEND_API_KEY"]);
    }
}
