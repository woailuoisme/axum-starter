use super::contracts::{MailError, MailManagerContract, Mailer};
use super::drivers::{LogMailer, ResendMailer, SmtpMailer};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

pub static MAIL_MANAGER: OnceLock<MailManager> = OnceLock::new();

pub struct MailManager {
    /// Cached driver instances — keyed by driver name.
    /// `RwLock` allows concurrent reads (most common path) with exclusive writes on first init.
    drivers: RwLock<HashMap<String, Arc<dyn Mailer>>>,
}

impl std::fmt::Debug for MailManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let drivers = self.drivers.read().unwrap();
        f.debug_struct("MailManager")
            .field("drivers", &drivers.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl Default for MailManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MailManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            drivers: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait::async_trait]
impl MailManagerContract for MailManager {
    /// Resolve a specific mailer driver by name.
    ///
    /// Supported drivers: `"smtp"`, `"resend"`, `"log"`.
    ///
    /// # Errors
    /// Returns [`MailError::UnsupportedDriver`] if the driver name is not recognized.
    async fn mailer(&self, name: &str) -> Result<Arc<dyn Mailer>, MailError> {
        // Fast path: already cached
        {
            let drivers = self.drivers.read().unwrap();
            if let Some(driver) = drivers.get(name) {
                return Ok(Arc::clone(driver));
            }
        }

        // Slow path: construct and cache
        let driver: Arc<dyn Mailer> = match name {
            "smtp" => Arc::new(SmtpMailer::from_config()),
            "resend" => Arc::new(ResendMailer::from_config()),
            "log" => Arc::new(LogMailer),
            _ => return Err(MailError::UnsupportedDriver(name.to_string())),
        };

        self.drivers
            .write()
            .unwrap()
            .insert(name.to_string(), Arc::clone(&driver));

        Ok(driver)
    }

    /// Resolve the default mailer configured in `mail.toml`.
    ///
    /// # Errors
    /// Returns [`MailError::UnsupportedDriver`] if the configured driver is not recognized.
    async fn default_mailer(&self) -> Result<Arc<dyn Mailer>, MailError> {
        let config = crate::configs::config();
        self.mailer(&config.mail.mailer).await
    }
}

/// Global helper to get the `MailManager` instance.
#[must_use]
pub fn manager() -> &'static MailManager {
    MAIL_MANAGER.get_or_init(MailManager::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn resolves_smtp_driver() {
        let mgr = MailManager::new();
        let driver = mgr.mailer("smtp").await.expect("smtp resolved");
        // Just verify it resolves — actual send requires a real SMTP server
        let _ = driver;
    }

    #[tokio::test]
    async fn resolves_resend_driver() {
        let mgr = MailManager::new();
        let driver = mgr.mailer("resend").await.expect("resend resolved");
        let _ = driver;
    }

    #[tokio::test]
    async fn resolves_log_driver() {
        let mgr = MailManager::new();
        let driver = mgr.mailer("log").await.expect("log resolved");
        let _ = driver;
    }

    #[tokio::test]
    async fn returns_error_for_unknown_driver() {
        let mgr = MailManager::new();
        let result = mgr.mailer("sendgrid").await;
        assert!(matches!(result, Err(MailError::UnsupportedDriver(_))));
    }

    #[tokio::test]
    async fn caches_driver_instance() {
        let mgr = MailManager::new();
        let d1 = mgr.mailer("log").await.expect("first resolve");
        let d2 = mgr.mailer("log").await.expect("second resolve");
        assert!(Arc::ptr_eq(&d1, &d2));
    }

    #[tokio::test]
    async fn resolves_default_mailer() {
        let mgr = manager();
        let mailer = mgr.default_mailer().await.expect("default mailer resolved");
        let _ = mailer;
    }
}
