use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ActorStore {
    kv_store: HashMap<String, String>,
}

impl ActorStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.kv_store.get(key).cloned()
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.kv_store.insert(key.to_string(), value.to_string());
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.kv_store.remove(key).is_some()
    }
}
