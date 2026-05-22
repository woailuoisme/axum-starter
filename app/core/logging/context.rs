use serde_json::Value;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

// Task-local context for async context propagation
tokio::task_local! {
    pub static TASK_CONTEXT: Arc<Mutex<serde_json::Map<String, Value>>>;
}

// Thread-local context for sync context propagation
thread_local! {
    pub static SHARED_CONTEXT: RefCell<serde_json::Map<String, Value>> = RefCell::new(serde_json::Map::new());
}

/// Helper function to gather global (both task-local and thread-local) context
#[must_use]
pub fn get_global_context() -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();

    // 1. Try task-local context
    let task_ctx_opt = TASK_CONTEXT.try_with(|ctx| {
        if let Ok(guard) = ctx.lock() {
            guard.clone()
        } else {
            serde_json::Map::new()
        }
    });

    if let Ok(task_map) = task_ctx_opt {
        map.extend(task_map);
    }

    // 2. Try thread-local context
    SHARED_CONTEXT.with(|ctx| {
        map.extend(ctx.borrow().clone());
    });

    map
}

/// Helper function to merge a `serde_json::Value` into an existing `serde_json::Map`
pub fn add_value_to_map(map: &mut serde_json::Map<String, Value>, val: Value) {
    if let Some(obj) = val.as_object() {
        for (k, v) in obj {
            map.insert(k.clone(), v.clone());
        }
    } else {
        map.insert("context_value".to_string(), val);
    }
}

/// Trait to support flexible log context arguments (e.g. `()`, `Value`, `Option<Value>`, etc.)
pub trait LogContext {
    fn into_context(self) -> Option<Value>;
}

impl LogContext for Option<Value> {
    fn into_context(self) -> Option<Value> {
        self
    }
}

impl LogContext for Value {
    fn into_context(self) -> Option<Value> {
        Some(self)
    }
}

impl LogContext for () {
    fn into_context(self) -> Option<Value> {
        None
    }
}

impl LogContext for serde_json::Map<String, Value> {
    fn into_context(self) -> Option<Value> {
        Some(Value::Object(self))
    }
}

impl LogContext for Option<serde_json::Map<String, Value>> {
    fn into_context(self) -> Option<Value> {
        self.map(Value::Object)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn converts_value_to_context() {
        let val = json!({"key": "value"});
        let ctx = val.into_context();
        assert!(ctx.is_some());
    }

    #[test]
    fn converts_unit_to_context() {
        let ctx = ().into_context();
        assert!(ctx.is_none());
    }

    #[test]
    fn converts_map_to_context() {
        let mut map = serde_json::Map::new();
        map.insert("test".to_string(), json!("value"));
        let ctx = map.into_context();
        assert!(ctx.is_some());
    }

    #[test]
    fn adds_value_to_map() {
        let mut map = serde_json::Map::new();
        add_value_to_map(&mut map, json!({"key": "value"}));
        assert_eq!(map.get("key"), Some(&json!("value")));
    }

    #[test]
    fn adds_non_object_value_to_map() {
        let mut map = serde_json::Map::new();
        add_value_to_map(&mut map, json!("string_value"));
        assert_eq!(map.get("context_value"), Some(&json!("string_value")));
    }
}
