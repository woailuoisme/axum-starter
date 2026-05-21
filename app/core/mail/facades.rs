use super::contracts::Mailer;
use super::messages::MailMessage;
use super::services::{MailError, SmtpMailer};

pub struct Mail;

impl Mail {
    pub async fn send(message: MailMessage) -> Result<(), MailError> {
        tokio::task::spawn_blocking(move || SmtpMailer::from_config().send(message))
            .await
            .map_err(|err| MailError::Join(err.to_string()))?
    }
}
