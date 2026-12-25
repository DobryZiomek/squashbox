//! Everything that ends up as pixels.

pub mod backdrop;
pub mod canvas;
pub mod dress;
pub mod font;
pub mod pix;
pub mod png;
pub mod terrain;
pub mod view;

/// A number nobody else has, to tell whether something is still the same.
pub fn next_stamp() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
