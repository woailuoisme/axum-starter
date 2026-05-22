use super::messages::MailMessage;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("email address is invalid: {0}")]
    Address(String),
    #[error("email message build failed: {0}")]
    Build(String),
    #[error("transport build failed: {0}")]
    Transport(String),
    #[error("email send failed: {0}")]
    Send(String),
    #[error("email worker failed: {0}")]
    Join(String),
    #[error("unsupported mailer driver: {0}")]
    UnsupportedDriver(String),
    #[error("mailer not configured: {0}")]
    NotConfigured(String),
}

/// Core mailer contract — mirrors Laravel's `Illuminate\Contracts\Mail\Mailer`.
///
/// Only `send` is in the trait to keep it dyn-compatible.
/// The `raw` convenience method lives on the `MailExt` extension trait below.
#[async_trait::async_trait]
pub trait Mailer: Send + Sync {
    /// Send the given mail message.
    async fn send(&self, message: MailMessage) -> Result<(), MailError>;
}

/// Extension methods for any `Mailer` — not part of the dyn-compatible core trait.
#[async_trait::async_trait]
pub trait MailExt: Mailer {
    /// Send a plain-text message to the given address (convenience shorthand).
    async fn raw(&self, to: &str, subject: &str, body: &str) -> Result<(), MailError> {
        self.send(MailMessage::new(to, subject, body)).await
    }
}

/// Blanket impl: every `Mailer` (including `Arc<dyn Mailer>`) automatically gets `MailExt`.
#[async_trait::async_trait]
impl<T: ?Sized + Mailer> MailExt for T {}

/// Mail manager contract — mirrors Laravel's `MailManager` public surface.
#[async_trait::async_trait]
pub trait MailManagerContract: Send + Sync {
    /// Resolve a specific mailer driver by name.
    ///
    /// # Errors
    /// Returns [`MailError::UnsupportedDriver`] if the driver is not recognized.
    async fn mailer(&self, name: &str) -> Result<std::sync::Arc<dyn Mailer>, MailError>;

    /// Resolve the default mailer configured in `mail.toml`.
    ///
    /// # Errors
    /// Returns [`MailError::UnsupportedDriver`] if the configured driver is not recognized.
    async fn default_mailer(&self) -> Result<std::sync::Arc<dyn Mailer>, MailError>;
}
