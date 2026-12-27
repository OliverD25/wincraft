//! The icons of the list. The first emoji of a run takes Windows some
//! hundred ms (it loads Direct2D and the font), so a worker draws them and
//! the list has their place empty until then. The small bitmaps are kept.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use crate::core::emoji_bitmap::{self, Bitmap};

/// An emoji and its height in pixels.
pub type Key = (String, u32);
/// None: Windows cannot draw it.
type Kept = HashMap<Key, Option<Arc<Bitmap>>>;

/// About 6 KB each at 175%.
const MOST: usize = 200;

static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Mutex::default);
static CAME: AtomicBool = AtomicBool::new(false);

/// The emoji, or what `make` has to draw.
pub fn get(emoji: &str, pixels: u32) -> Result<Option<Arc<Bitmap>>, Key> {
    let kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (emoji.to_string(), pixels);
    kept.get(&key).cloned().ok_or(key)
}

/// Draws them on a worker; `came` tells when they are there.
pub fn make(keys: Vec<Key>) {
    if keys.is_empty() {
        return;
    }
    let started = deck_engine::workers::run(move || make_now(keys));
    if let Err(err) = started {
        log::warn!("Fleet: no thread for the icons of the list: {err}");
    }
}

pub fn make_now(keys: Vec<Key>) {
    for (emoji, pixels) in keys {
        let bitmap = emoji_bitmap::render(&emoji, pixels).ok().map(Arc::new);
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.len() >= MOST {
            kept.clear();
        }
        kept.insert((emoji, pixels), bitmap);
    }
    CAME.store(true, Ordering::Release);
}

/// Whether new ones came since the last call.
pub fn came() -> bool {
    CAME.swap(false, Ordering::AcqRel)
}
