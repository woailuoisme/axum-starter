use super::messages::MailMessage;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("email address is invalid: {0}")]
    Address(String),
    #[error("email message build failed: {0}")]
    Build(String),
    #[error("smtp transport build failed: {0}")]
    Transport(String),
    #[error("email send failed: {0}")]
    Send(String),
    #[error("email worker failed: {0}")]
    Join(String),
}

pub struct SmtpMailer {
    host: String,
    port: u16,
    username: Option<String>,
    password: Option<String>,
    from_address: String,
}

impl SmtpMailer {
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            host: config.mail.host.clone(),
            port: config.mail.port,
            username: config.mail_username().map(str::to_string),
            password: config.mail_password().map(str::to_string),
            from_address: config.mail.from_address.clone(),
        }
    }

    const fn is_configured(&self) -> bool {
        self.username.is_some() && self.password.is_some()
    }
}

impl super::contracts::Mailer for SmtpMailer {
    fn send(&self, message: MailMessage) -> Result<(), MailError> {
        if !self.is_configured() {
            return Ok(());
        }

        let email = Message::builder()
            .from(
                self.from_address
                    .parse()
                    .map_err(|err| MailError::Address(format!("from: {err}")))?,
            )
            .to(message
                .to
                .parse()
                .map_err(|err| MailError::Address(format!("to: {err}")))?)
            .subject(message.subject)
            .body(message.body)
            .map_err(|err| MailError::Build(err.to_string()))?;

        let username = self.username.clone().unwrap_or_default();
        let password = self.password.clone().unwrap_or_default();
        let mailer = SmtpTransport::starttls_relay(&self.host)
            .map_err(|err| MailError::Transport(err.to_string()))?
            .port(self.port)
            .credentials(Credentials::new(username, password))
            .build();

        mailer
            .send(&email)
            .map(|_| ())
            .map_err(|err| MailError::Send(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mail::contracts::Mailer;

    #[test]
    fn skips_send_when_credentials_are_missing() {
        let mailer = SmtpMailer {
            host: "127.0.0.1".to_string(),
            port: 587,
            username: None,
            password: None,
            from_address: "noreply@example.com".to_string(),
        };

        let message = MailMessage::new("user@example.com", "Subject", "Body");

        assert!(mailer.send(message).is_ok());
    }
}
