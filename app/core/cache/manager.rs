use super::contracts::CacheStore;
use super::drivers::array::ArrayCacheStore;
use std::sync::OnceLock;

static CACHE_STORE: OnceLock<Box<dyn CacheStore>> = OnceLock::new();

pub fn get_store() -> &'static dyn CacheStore {
    CACHE_STORE
        .get_or_init(|| Box::new(ArrayCacheStore::new()))
        .as_ref()
}

pub fn init_store(store: Box<dyn CacheStore>) {
    let _ = CACHE_STORE.set(store);
}
