use std::sync::Arc;

use dioxus::prelude::*;
use session::Storage;

/// Gives the game its storage. Call it in a component above `GameScreen`.
pub fn use_storage_provider<S: Storage + 'static>(storage: S) {
    use_context_provider(|| Arc::new(storage) as Arc<dyn Storage>);
}

pub(crate) fn use_storage() -> Arc<dyn Storage> {
    use_context()
}
