use crate::core::mail::contracts::{MailError, Mailer};
use crate::core::mail::messages::MailMessage;

/// Log mailer — mirrors Laravel's `log` mail driver.
///
/// Does not send any real email. Instead, writes the full message details
/// to the tracing log at `DEBUG` level. Useful for local development.
pub struct LogMailer;

#[async_trait::async_trait]
impl Mailer for LogMailer {
    async fn send(&self, message: MailMessage) -> Result<(), MailError> {
        tracing::debug!(
            target: "mail",
            to = ?message.to,
            cc = ?message.cc,
            bcc = ?message.bcc,
            subject = %message.subject,
            body = %message.effective_body(),
            attachments = message.attachments.len(),
            "[log mailer] email would be sent",
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mail::contracts::MailExt;

    #[tokio::test]
    async fn always_succeeds() {
        let mailer = LogMailer;
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(mailer.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn raw_always_succeeds() {
        let mailer = LogMailer;
        assert!(mailer
            .raw("user@example.com", "Subject", "Body")
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn handles_full_message() {
        let mailer = LogMailer;
        let msg = MailMessage::default()
            .to("a@example.com")
            .cc("b@example.com")
            .bcc("c@example.com")
            .reply_to("r@example.com")
            .subject("Full Test")
            .text("plain")
            .html("<p>html</p>")
            .attach("file.txt", b"data".to_vec());
        assert!(mailer.send(msg).await.is_ok());
    }
}
