/// Service provider for the mail system — mirrors Laravel's `MailServiceProvider`.
pub struct MailServiceProvider;

impl MailServiceProvider {
    /// Register any application services.
    ///
    /// The mail manager is lazily initialized via `OnceLock` on first access.
    pub const fn register() {}

    /// Boot any application services.
    pub const fn boot() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_does_not_panic() {
        MailServiceProvider::register();
    }

    #[test]
    fn boot_does_not_panic() {
        MailServiceProvider::boot();
    }
}
