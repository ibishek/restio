//! Shared application state held via Tauri's managed state.
use crate::error::AppError;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use tokio::task::{AbortHandle, JoinHandle};

const MAX_IN_FLIGHT: usize = 8;

#[derive(Default)]
pub struct RequestRegistry(Mutex<HashMap<String, AbortHandle>>);

impl RequestRegistry {
    // Admission, spawning and registration are atomic with respect to cancellation.
    pub fn start<T: Send + 'static>(
        &self,
        id: &str,
        request: impl Future<Output = T> + Send + 'static,
    ) -> Result<JoinHandle<T>, AppError> {
        let mut running = self.0.lock().unwrap();
        if running.contains_key(id) {
            return Err(AppError::Request("Request ID is already running".into()));
        }
        if running.len() >= MAX_IN_FLIGHT {
            return Err(AppError::Request(
                "8 requests are already running. Wait for one to finish or cancel it.".into(),
            ));
        }
        let task = tokio::spawn(request);
        running.insert(id.to_owned(), task.abort_handle());
        Ok(task)
    }

    pub fn remove(&self, run_id: &str) {
        self.0.lock().unwrap().remove(run_id);
    }

    // Keep the slot reserved until the task actually exits.
    pub fn abort(&self, run_id: &str) {
        if let Some(handle) = self.0.lock().unwrap().get(run_id) {
            handle.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::pending;

    #[test]
    fn refuses_duplicates_and_reuses_slots_only_after_cleanup() {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(async {
                let registry = RequestRegistry::default();
                let task = registry.start("first", pending::<()>()).unwrap();
                assert!(registry.start("first", pending::<()>()).is_err());
                for i in 1..MAX_IN_FLIGHT {
                    drop(registry.start(&i.to_string(), pending::<()>()).unwrap());
                }
                registry.abort("first");
                assert!(registry.start("extra", pending::<()>()).is_err());
                assert!(task.await.unwrap_err().is_cancelled());
                registry.remove("first");
                assert!(registry.start("extra", pending::<()>()).is_ok());
            });
    }
}
