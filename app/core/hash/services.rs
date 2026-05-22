/// Service provider for the hashing system — mirrors Laravel's `HashServiceProvider`.
///
/// Responsible for registering and booting the hashing infrastructure.
/// The `HashManager` is lazily initialized via `OnceLock`, so no explicit
/// registration step is required at startup.
pub struct HashServiceProvider;

impl HashServiceProvider {
    /// Register any application services.
    ///
    /// The hashing manager is lazily initialized on first use, so this is a no-op.
    /// Override this method if you need to pre-register custom drivers.
    pub const fn register() {
        // HashManager is lazily initialized via OnceLock on first access.
    }

    /// Boot any application services.
    ///
    /// Called after all service providers have been registered.
    pub const fn boot() {
        // No active boot step required for the hashing subsystem.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_does_not_panic() {
        HashServiceProvider::register();
    }

    #[test]
    fn boot_does_not_panic() {
        HashServiceProvider::boot();
    }
}
