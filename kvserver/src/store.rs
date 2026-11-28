use std::{collections::HashMap, sync::Arc};

use std::sync::Mutex;

#[derive(Debug, Clone, Default)]
pub struct Store {
    kv_store: Arc<Mutex<HashMap<String, String>>>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let store = self.kv_store.lock().unwrap();
        store.get(key).cloned()
    }

    pub fn set(&self, key: &str, value: &str) {
        let mut store = self.kv_store.lock().unwrap();
        store.insert(key.to_string(), value.to_string());
    }
    pub fn delete(&self, key: &str) -> bool {
        let mut store = self.kv_store.lock().unwrap();
        store.remove(key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::store::Store;

    #[test]
    fn test_store_operations() {
        let store = Store::new();
        store.set("key1", "value1");
        assert_eq!(store.get("key1"), Some("value1".to_string()));
        assert_eq!(store.get("key2"), None);
        store.set("key1", "value2");
        assert_eq!(store.get("key1"), Some("value2".to_string()));
        store.set("key2", "value2");
        assert_eq!(store.get("key2"), Some("value2".to_string()));
        assert!(store.delete("key2"));
        assert_eq!(store.get("key2"), None);
        assert_eq!(store.get("key1"), Some("value2".to_string()));
        assert!(!store.delete("missing"));

        let a = Store::new();
        let b = a.clone();
        a.set("k", "v");
        assert_eq!(b.get("k").as_deref(), Some("v"));
        assert!(b.delete("k"));
        assert_eq!(a.get("k"), None);
    }
}
