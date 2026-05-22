use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct MailConfig {
    pub mailer: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub encryption: String,
    pub from_address: String,
    pub from_name: String,
    /// Resend API key — required when `mailer = "resend"`
    pub resend_api_key: String,
}

impl MailConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.mailer, &["MAIL_MAILER"]);
        super::super::apply_string(&mut self.host, &["MAIL_HOST", "SMTP_HOST"]);
        super::super::apply_u16(&mut self.port, &["MAIL_PORT", "SMTP_PORT"]);
        super::super::apply_string(&mut self.username, &["MAIL_USERNAME", "SMTP_USERNAME"]);
        super::super::apply_string(&mut self.password, &["MAIL_PASSWORD", "SMTP_PASSWORD"]);
        super::super::apply_string(&mut self.encryption, &["MAIL_ENCRYPTION"]);
        super::super::apply_string(&mut self.from_address, &["MAIL_FROM_ADDRESS", "MAIL_FROM"]);
        super::super::apply_string(&mut self.from_name, &["MAIL_FROM_NAME"]);
        super::super::apply_string(&mut self.resend_api_key, &["RESEND_API_KEY"]);
    }
}
