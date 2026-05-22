pub struct HashServiceProvider;

impl HashServiceProvider {
    /// Boot any application services.
    pub const fn boot() {
        // Hashing manager is lazily initialized, so no active boot step is required.
    }
}
