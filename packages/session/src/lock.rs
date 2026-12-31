use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks it even if another thread panicked while holding it, so that the station is still saved.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
