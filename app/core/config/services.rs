pub struct ConfigServiceProvider;

impl ConfigServiceProvider {
    /// Boot any application services.
    pub const fn boot() {
        // Config is initialized statically on first access, no active boot step is required.
    }
}
