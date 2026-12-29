//! Encoders that are on disk but still loading.
//!
//! The server answers from the start, and until the encoders are there it
//! orders memories without them. So the same question, asked a moment after
//! the start and again a second later, came in two orders, whichever way the
//! race went. A recall now waits for them, for as long as loading takes and
//! never longer than `MOST`. A download is not waited for.

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// The longest a recall waits: loading takes a fraction of it, except on a
/// very busy machine, where an answer in the other order is better than none.
const MOST: Duration = Duration::from_secs(5);

#[derive(Clone, Default)]
pub struct Coming(Arc<(Mutex<bool>, Condvar)>);

/// Says so when it goes, also when loading failed or panicked.
pub struct Loading(Coming);

impl Coming {
    pub fn new() -> (Self, Loading) {
        let c = Self::default();
        (c.clone(), Loading(c))
    }

    pub fn wait(&self) {
        self.wait_for(MOST);
    }

    /// Whether loading had ended within `most`.
    fn wait_for(&self, most: Duration) -> bool {
        let (done, told) = &*self.0;
        let done = done.lock().unwrap_or_else(PoisonError::into_inner);
        let r = told.wait_timeout_while(done, most, |d| !*d).unwrap_or_else(PoisonError::into_inner);
        *r.0
    }
}

impl Drop for Loading {
    fn drop(&mut self) {
        let (done, told) = &*self.0.0;
        *done.lock().unwrap_or_else(PoisonError::into_inner) = true;
        told.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recall_waits_until_loading_ends_however_it_ends() {
        let (c, loading) = Coming::new();
        assert!(!c.wait_for(Duration::from_millis(10)));
        let other = c.clone();
        let t = std::thread::spawn(move || other.wait_for(Duration::from_secs(60)));
        drop(loading);
        assert!(t.join().unwrap());
        assert!(c.wait_for(Duration::ZERO));
        let (c, loading) = Coming::new();
        let failed = std::thread::spawn(move || {
            let _loading = loading;
            panic!("no such model");
        });
        assert!(failed.join().is_err());
        assert!(c.wait_for(Duration::ZERO));
    }
}
