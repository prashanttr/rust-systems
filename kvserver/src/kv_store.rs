use std::future::Future;

use crate::{actor::StoreHandle, error::KvError, store::Store};

pub trait KvStore: Send + Sync + 'static {
    fn get(&self, key: &str) -> impl Future<Output = Result<Option<String>, KvError>> + Send;
    fn set(&self, key: &str, value: &str) -> impl Future<Output = Result<(), KvError>> + Send;
    fn delete(&self, key: &str) -> impl Future<Output = Result<bool, KvError>> + Send;
}

impl KvStore for StoreHandle {
    async fn get(&self, key: &str) -> Result<Option<String>, KvError> {
        StoreHandle::get(self, key).await // delegate to the inherent method
    }

    async fn set(&self, key: &str, value: &str) -> Result<(), KvError> {
        StoreHandle::set(self, key, value).await // delegate to the inherent method
    }

    async fn delete(&self, key: &str) -> Result<bool, KvError> {
        StoreHandle::delete(self, key).await // delegate to the inherent method
    }
}

impl KvStore for Store {
    async fn get(&self, key: &str) -> Result<Option<String>, KvError> {
        Ok(Store::get(self, key)) // sync call; a mutex can't fail here
    }

    async fn set(&self, key: &str, value: &str) -> Result<(), KvError> {
        Store::set(self, key, value); // sync call; a mutex can't fail here
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<bool, KvError> {
        Ok(Store::delete(self, key)) // sync call; a mutex can't fail here
    }
}
