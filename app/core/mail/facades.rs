use super::contracts::{MailError, MailExt, MailManagerContract, Mailer};
use super::manager::manager;
use super::messages::MailMessage;
use std::sync::Arc;

/// Static facade for the mail system — mirrors Laravel's `Mail` facade.
///
/// # Examples
/// ```rust,ignore
/// // Send with default driver
/// Mail::send(MailMessage::new("user@example.com", "Welcome", "Hello!")).await?;
///
/// // Send plain text shorthand
/// Mail::raw("user@example.com", "Subject", "Body").await?;
///
/// // Use a specific driver
/// Mail::mailer("resend").await?.send(message).await?;
///
/// // Builder-style
/// Mail::to("user@example.com")
///     .subject("Hello")
///     .html("<p>Hi</p>")
///     .send_with_default()
///     .await?;
/// ```
pub struct Mail;

impl Mail {
    /// Send the given message using the default mailer.
    ///
    /// # Errors
    /// Returns [`MailError`] if driver resolution or sending fails.
    pub async fn send(message: MailMessage) -> Result<(), MailError> {
        manager().default_mailer().await?.send(message).await
    }

    /// Send a plain-text message to the given address (convenience shorthand).
    ///
    /// # Errors
    /// Returns [`MailError`] if driver resolution or sending fails.
    pub async fn raw(to: &str, subject: &str, body: &str) -> Result<(), MailError> {
        manager()
            .default_mailer()
            .await?
            .raw(to, subject, body)
            .await
    }

    /// Resolve a specific mailer driver by name.
    ///
    /// # Errors
    /// Returns [`MailError::UnsupportedDriver`] if the driver is not recognized.
    pub async fn mailer(name: &str) -> Result<Arc<dyn Mailer>, MailError> {
        manager().mailer(name).await
    }

    /// Start building a message with the given recipient.
    /// Returns a [`MailMessage`] builder — call `.send_with_default().await` to dispatch.
    #[must_use]
    pub fn to(address: impl Into<String>) -> MailMessage {
        MailMessage::default().to(address)
    }
}

/// Extension trait to allow `MailMessage` to dispatch itself.
#[allow(async_fn_in_trait)]
pub trait SendableMessage {
    /// Send this message using the default mailer.
    ///
    /// # Errors
    /// Returns [`MailError`] if driver resolution or sending fails.
    async fn send_with_default(self) -> Result<(), MailError>;

    /// Send this message using the named mailer driver.
    ///
    /// # Errors
    /// Returns [`MailError`] if driver resolution or sending fails.
    async fn send_with(self, driver: &str) -> Result<(), MailError>;
}

impl SendableMessage for MailMessage {
    async fn send_with_default(self) -> Result<(), MailError> {
        Mail::send(self).await
    }

    async fn send_with(self, driver: &str) -> Result<(), MailError> {
        Mail::mailer(driver).await?.send(self).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Mail::send ────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn send_with_default_driver_does_not_panic() {
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(Mail::send(msg).await.is_ok());
    }

    // ── Mail::raw ─────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn raw_with_default_driver_does_not_panic() {
        assert!(Mail::raw("user@example.com", "Subject", "Body")
            .await
            .is_ok());
    }

    // ── Mail::mailer ──────────────────────────────────────────────────────────

    #[tokio::test]
    async fn mailer_resolves_smtp() {
        let driver = Mail::mailer("smtp").await.expect("smtp resolved");
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(driver.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn mailer_resolves_resend() {
        let driver = Mail::mailer("resend").await.expect("resend resolved");
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(driver.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn mailer_resolves_log() {
        let driver = Mail::mailer("log").await.expect("log resolved");
        let msg = MailMessage::new("user@example.com", "Subject", "Body");
        assert!(driver.send(msg).await.is_ok());
    }

    #[tokio::test]
    async fn mailer_returns_error_for_unknown_driver() {
        let result = Mail::mailer("sendgrid").await;
        assert!(matches!(result, Err(MailError::UnsupportedDriver(_))));
    }

    // ── Mail::to builder ──────────────────────────────────────────────────────

    #[test]
    fn to_returns_message_with_recipient() {
        let msg = Mail::to("user@example.com");
        assert_eq!(msg.to, vec!["user@example.com"]);
    }

    #[tokio::test]
    async fn to_builder_send_with_default() {
        let result = Mail::to("user@example.com")
            .subject("Hello")
            .text("World")
            .send_with_default()
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn to_builder_send_with_log_driver() {
        let result = Mail::to("user@example.com")
            .subject("Hello")
            .html("<p>World</p>")
            .send_with("log")
            .await;
        assert!(result.is_ok());
    }

    // ── raw via driver ────────────────────────────────────────────────────────

    #[tokio::test]
    async fn raw_via_log_driver() {
        let driver = Mail::mailer("log").await.expect("log resolved");
        assert!(driver.raw("u@example.com", "Sub", "Body").await.is_ok());
    }

    // ── full workflow ─────────────────────────────────────────────────────────

    #[tokio::test]
    async fn full_message_with_all_fields_via_log_driver() {
        let result = Mail::to("a@example.com")
            .cc("b@example.com")
            .bcc("c@example.com")
            .reply_to("r@example.com")
            .from("custom@example.com")
            .from_name("Custom")
            .subject("Full Test")
            .text("plain body")
            .html("<p>html body</p>")
            .attach("file.txt", b"content".to_vec())
            .send_with("log")
            .await;
        assert!(result.is_ok());
    }
}
