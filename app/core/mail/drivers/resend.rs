use crate::core::mail::contracts::{MailError, Mailer};
use crate::core::mail::messages::MailMessage;
use resend_rs::types::{CreateAttachment, CreateEmailBaseOptions};
use resend_rs::Resend;

pub struct ResendMailer {
    api_key: String,
    from_address: String,
    from_name: String,
}

impl ResendMailer {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            api_key: config.mail.resend_api_key.clone(),
            from_address: config.mail.from_address.clone(),
            from_name: config.mail.from_name.clone(),
        }
    }

    const fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }
}

#[async_trait::async_trait]
impl Mailer for ResendMailer {
    async fn send(&self, message: MailMessage) -> Result<(), MailError> {
        if !self.is_configured() {
            return Ok(()); // dev/test: silently skip when no API key
        }

        let from_addr = message.from.as_deref().unwrap_or(&self.from_address);
        let from_name = message.from_name.as_deref().unwrap_or(&self.from_name);
        let from = format!("{from_name} <{from_addr}>");

        // resend-rs `to` accepts `Vec<String>`
        let mut opts = CreateEmailBaseOptions::new(from, message.to.clone(), &message.subject);

        // Body: HTML preferred, falls back to text
        if let Some(ref html) = message.html_body {
            opts = opts.with_html(html);
        } else if let Some(ref text) = message.text_body {
            opts = opts.with_text(text);
        }

        // Cc / Bcc — API accepts one address at a time
        for addr in &message.cc {
            opts = opts.with_cc(addr);
        }
        for addr in &message.bcc {
            opts = opts.with_bcc(addr);
        }

        // Reply-To — API method is `with_reply`
        if let Some(ref reply_to) = message.reply_to {
            opts = opts.with_reply(reply_to);
        }

        // Attachments
        for (filename, content) in &message.attachments {
            let attachment = CreateAttachment::from(content.as_slice()).with_filename(filename);
            opts = opts.with_attachment(attachment);
        }

        let client = Resend::new(&self.api_key);
        client
            .emails
            .send(opts)
            .await
            .map(|_| ())
            .map_err(|e| MailError::Send(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unconfigured() -> ResendMailer {
        ResendMailer {
            api_key: String::new(),
            from_address: "noreply@example.com".to_string(),
            from_name: "Test".to_string(),
        }
    }

    #[tokio::test]
    async fn skips_send_when_not_configured() {
        let mailer = unconfigured();
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(mailer.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn skips_full_message_when_not_configured() {
        let mailer = unconfigured();
        let msg = MailMessage::default()
            .to("a@example.com")
            .cc("b@example.com")
            .bcc("c@example.com")
            .reply_to("r@example.com")
            .subject("Test")
            .html("<p>hi</p>")
            .attach("f.txt", b"data".to_vec());
        assert!(mailer.send(msg).await.is_ok());
    }
}
