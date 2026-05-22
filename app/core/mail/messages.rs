/// A mail message — mirrors Laravel's `Mailable` / `Message` builder.
#[derive(Clone, Debug, Default)]
pub struct MailMessage {
    /// Primary recipients (To:)
    pub to: Vec<String>,
    /// Carbon-copy recipients (Cc:)
    pub cc: Vec<String>,
    /// Blind carbon-copy recipients (Bcc:)
    pub bcc: Vec<String>,
    /// Reply-To address (overrides From: for replies)
    pub reply_to: Option<String>,
    /// From address override (falls back to config `from_address`)
    pub from: Option<String>,
    /// From name override (falls back to config `from_name`)
    pub from_name: Option<String>,
    /// Email subject line
    pub subject: String,
    /// Plain-text body
    pub text_body: Option<String>,
    /// HTML body
    pub html_body: Option<String>,
    /// File attachments as `(filename, content_bytes)` pairs
    pub attachments: Vec<(String, Vec<u8>)>,
}

impl MailMessage {
    /// Create a new message with a single recipient, subject, and plain-text body.
    #[must_use]
    pub fn new(to: impl Into<String>, subject: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            to: vec![to.into()],
            subject: subject.into(),
            text_body: Some(body.into()),
            ..Self::default()
        }
    }

    /// Set the primary recipient(s).
    #[must_use]
    pub fn to(mut self, address: impl Into<String>) -> Self {
        self.to.push(address.into());
        self
    }

    /// Add a Cc recipient.
    #[must_use]
    pub fn cc(mut self, address: impl Into<String>) -> Self {
        self.cc.push(address.into());
        self
    }

    /// Add a Bcc recipient.
    #[must_use]
    pub fn bcc(mut self, address: impl Into<String>) -> Self {
        self.bcc.push(address.into());
        self
    }

    /// Set the Reply-To address.
    #[must_use]
    pub fn reply_to(mut self, address: impl Into<String>) -> Self {
        self.reply_to = Some(address.into());
        self
    }

    /// Override the From address for this message.
    #[must_use]
    pub fn from(mut self, address: impl Into<String>) -> Self {
        self.from = Some(address.into());
        self
    }

    /// Override the From name for this message.
    #[must_use]
    pub fn from_name(mut self, name: impl Into<String>) -> Self {
        self.from_name = Some(name.into());
        self
    }

    /// Set the email subject.
    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = subject.into();
        self
    }

    /// Set the plain-text body.
    #[must_use]
    pub fn text(mut self, body: impl Into<String>) -> Self {
        self.text_body = Some(body.into());
        self
    }

    /// Set the HTML body.
    #[must_use]
    pub fn html(mut self, body: impl Into<String>) -> Self {
        self.html_body = Some(body.into());
        self
    }

    /// Attach a file by name and raw bytes.
    #[must_use]
    pub fn attach(mut self, filename: impl Into<String>, content: Vec<u8>) -> Self {
        self.attachments.push((filename.into(), content));
        self
    }

    /// Returns the effective body string (HTML preferred, falls back to text).
    #[must_use]
    pub fn effective_body(&self) -> &str {
        self.html_body
            .as_deref()
            .or(self.text_body.as_deref())
            .unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sets_to_subject_and_text_body() {
        let msg = MailMessage::new("a@example.com", "Hello", "World");
        assert_eq!(msg.to, vec!["a@example.com"]);
        assert_eq!(msg.subject, "Hello");
        assert_eq!(msg.text_body.as_deref(), Some("World"));
    }

    #[test]
    fn builder_methods_chain_correctly() {
        let msg = MailMessage::default()
            .to("a@example.com")
            .cc("b@example.com")
            .bcc("c@example.com")
            .reply_to("r@example.com")
            .from("f@example.com")
            .from_name("Sender")
            .subject("Test")
            .text("plain")
            .html("<p>html</p>")
            .attach("file.txt", b"data".to_vec());

        assert_eq!(msg.to, vec!["a@example.com"]);
        assert_eq!(msg.cc, vec!["b@example.com"]);
        assert_eq!(msg.bcc, vec!["c@example.com"]);
        assert_eq!(msg.reply_to.as_deref(), Some("r@example.com"));
        assert_eq!(msg.from.as_deref(), Some("f@example.com"));
        assert_eq!(msg.from_name.as_deref(), Some("Sender"));
        assert_eq!(msg.subject, "Test");
        assert_eq!(msg.text_body.as_deref(), Some("plain"));
        assert_eq!(msg.html_body.as_deref(), Some("<p>html</p>"));
        assert_eq!(msg.attachments.len(), 1);
    }

    #[test]
    fn effective_body_prefers_html() {
        let msg = MailMessage::default().text("plain").html("<p>html</p>");
        assert_eq!(msg.effective_body(), "<p>html</p>");
    }

    #[test]
    fn effective_body_falls_back_to_text() {
        let msg = MailMessage::default().text("plain");
        assert_eq!(msg.effective_body(), "plain");
    }

    #[test]
    fn effective_body_returns_empty_when_no_body() {
        let msg = MailMessage::default();
        assert_eq!(msg.effective_body(), "");
    }
}
