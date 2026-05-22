use crate::core::mail::contracts::{MailError, Mailer};
use crate::core::mail::messages::MailMessage;
use lettre::message::{Attachment, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

pub struct SmtpMailer {
    host: String,
    port: u16,
    username: Option<String>,
    password: Option<String>,
    from_address: String,
    from_name: String,
    encryption: String,
}

impl SmtpMailer {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            host: config.mail.host.clone(),
            port: config.mail.port,
            username: crate::configs::config().mail_username().map(str::to_string),
            password: crate::configs::config().mail_password().map(str::to_string),
            from_address: config.mail.from_address.clone(),
            from_name: config.mail.from_name.clone(),
            encryption: config.mail.encryption.clone(),
        }
    }

    const fn is_configured(&self) -> bool {
        self.username.is_some() && self.password.is_some()
    }

    fn build_lettre_message(&self, message: &MailMessage) -> Result<Message, MailError> {
        let from_addr = message.from.as_deref().unwrap_or(&self.from_address);
        let from_name = message.from_name.as_deref().unwrap_or(&self.from_name);

        let from: lettre::message::Mailbox = format!("{from_name} <{from_addr}>")
            .parse()
            .map_err(|e| MailError::Address(format!("from: {e}")))?;

        let mut builder = Message::builder().from(from);

        for addr in &message.to {
            builder = builder.to(addr
                .parse()
                .map_err(|e| MailError::Address(format!("to: {e}")))?);
        }
        for addr in &message.cc {
            builder = builder.cc(addr
                .parse()
                .map_err(|e| MailError::Address(format!("cc: {e}")))?);
        }
        for addr in &message.bcc {
            builder = builder.bcc(
                addr.parse()
                    .map_err(|e| MailError::Address(format!("bcc: {e}")))?,
            );
        }
        if let Some(ref reply_to) = message.reply_to {
            builder = builder.reply_to(
                reply_to
                    .parse()
                    .map_err(|e| MailError::Address(format!("reply_to: {e}")))?,
            );
        }

        builder = builder.subject(&message.subject);

        // Build body: multipart if attachments present, otherwise single part
        let email = if message.attachments.is_empty() {
            match (&message.html_body, &message.text_body) {
                (Some(html), Some(text)) => builder
                    .multipart(
                        MultiPart::alternative()
                            .singlepart(SinglePart::plain(text.clone()))
                            .singlepart(SinglePart::html(html.clone())),
                    )
                    .map_err(|e| MailError::Build(e.to_string()))?,
                (Some(html), None) => builder
                    .singlepart(SinglePart::html(html.clone()))
                    .map_err(|e| MailError::Build(e.to_string()))?,
                (None, Some(text)) => builder
                    .singlepart(SinglePart::plain(text.clone()))
                    .map_err(|e| MailError::Build(e.to_string()))?,
                (None, None) => builder
                    .singlepart(SinglePart::plain(String::new()))
                    .map_err(|e| MailError::Build(e.to_string()))?,
            }
        } else {
            let mut mp =
                MultiPart::mixed().multipart(match (&message.html_body, &message.text_body) {
                    (Some(html), Some(text)) => MultiPart::alternative()
                        .singlepart(SinglePart::plain(text.clone()))
                        .singlepart(SinglePart::html(html.clone())),
                    (Some(html), None) => {
                        MultiPart::alternative().singlepart(SinglePart::html(html.clone()))
                    },
                    _ => MultiPart::alternative().singlepart(SinglePart::plain(
                        message.text_body.clone().unwrap_or_default(),
                    )),
                });

            for (filename, content) in &message.attachments {
                let attachment = Attachment::new(filename.clone())
                    .body(content.clone(), "application/octet-stream".parse().unwrap());
                mp = mp.singlepart(attachment);
            }

            builder
                .multipart(mp)
                .map_err(|e| MailError::Build(e.to_string()))?
        };

        Ok(email)
    }
}

#[async_trait::async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, message: MailMessage) -> Result<(), MailError> {
        if !self.is_configured() {
            return Ok(()); // dev/test: silently skip when no credentials
        }

        let email = self.build_lettre_message(&message)?;

        let username = self.username.clone().unwrap_or_default();
        let password = self.password.clone().unwrap_or_default();
        let creds = Credentials::new(username, password);

        let transport: AsyncSmtpTransport<Tokio1Executor> =
            match self.encryption.to_lowercase().as_str() {
                "tls" | "ssl" => AsyncSmtpTransport::<Tokio1Executor>::relay(&self.host)
                    .map_err(|e| MailError::Transport(e.to_string()))?
                    .port(self.port)
                    .credentials(creds)
                    .build(),
                _ => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&self.host)
                    .map_err(|e| MailError::Transport(e.to_string()))?
                    .port(self.port)
                    .credentials(creds)
                    .build(),
            };

        transport
            .send(email)
            .await
            .map(|_| ())
            .map_err(|e| MailError::Send(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mail::contracts::MailExt;

    fn unconfigured() -> SmtpMailer {
        SmtpMailer {
            host: "127.0.0.1".to_string(),
            port: 587,
            username: None,
            password: None,
            from_address: "noreply@example.com".to_string(),
            from_name: "Test".to_string(),
            encryption: "starttls".to_string(),
        }
    }

    #[tokio::test]
    async fn skips_send_when_not_configured() {
        let mailer = unconfigured();
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(mailer.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn raw_skips_when_not_configured() {
        let mailer = unconfigured();
        assert!(mailer
            .raw("user@example.com", "Subject", "Body")
            .await
            .is_ok());
    }

    #[test]
    fn build_lettre_message_with_html_and_text() {
        let mailer = unconfigured();
        let msg = MailMessage::default()
            .to("user@example.com")
            .subject("Test")
            .text("plain text")
            .html("<p>html</p>");
        assert!(mailer.build_lettre_message(&msg).is_ok());
    }

    #[test]
    fn build_lettre_message_with_cc_bcc_reply_to() {
        let mailer = unconfigured();
        let msg = MailMessage::default()
            .to("a@example.com")
            .cc("b@example.com")
            .bcc("c@example.com")
            .reply_to("r@example.com")
            .subject("Test")
            .text("body");
        assert!(mailer.build_lettre_message(&msg).is_ok());
    }

    #[test]
    fn build_lettre_message_with_attachment() {
        let mailer = unconfigured();
        let msg = MailMessage::default()
            .to("a@example.com")
            .subject("Test")
            .text("body")
            .attach("file.txt", b"content".to_vec());
        assert!(mailer.build_lettre_message(&msg).is_ok());
    }

    #[test]
    fn build_lettre_message_with_from_override() {
        let mailer = unconfigured();
        let msg = MailMessage::default()
            .to("a@example.com")
            .from("custom@example.com")
            .from_name("Custom Sender")
            .subject("Test")
            .text("body");
        assert!(mailer.build_lettre_message(&msg).is_ok());
    }
}
