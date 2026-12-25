//! Help from a graphics card, through Vulkan. Nothing in here is needed to play: without a card, or
//! if it gives up, the library does the same work on the processor.

pub mod flow;
pub mod paint;
#[cfg(test)]
mod tests;

use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// A graphics card that is ready to work.
#[derive(Clone)]
pub struct Card {
    pub name: String,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    failed: Arc<AtomicBool>,
}

/// Nothing here ever has to wait for long, so no runtime is needed.
fn wait<T>(f: impl Future<Output = T>) -> Option<T> {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..10_000 {
        if let Poll::Ready(x) = f.as_mut().poll(&mut cx) {
            return Some(x);
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    None
}

pub fn instance() -> wgpu::Instance {
    let mut how = wgpu::InstanceDescriptor::new_without_display_handle();
    how.backends = wgpu::Backends::VULKAN;
    how.flags = wgpu::InstanceFlags::empty();
    wgpu::Instance::new(how)
}

impl Card {
    /// The fastest card that can draw on `surface`, if there is one. Programs that only pretend to
    /// be a card don't count, ours is quicker than those.
    pub fn find(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'static>>) -> Option<(Card, wgpu::Adapter)> {
        let how = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: surface, apply_limit_buckets: false };
        let adapter = wait(instance.request_adapter(&how))?.ok()?;
        let about = adapter.get_info();
        if about.device_type == wgpu::DeviceType::Cpu {
            return None;
        }
        let how = wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: adapter.limits(),
            default_queue: Default::default(),
            experimental_features: Default::default(),
            memory_hints: Default::default(),
            trace: Default::default(),
        };
        let (device, queue) = wait(adapter.request_device(&how))?.ok()?;
        let failed = Arc::new(AtomicBool::new(false));
        let (a, b) = (failed.clone(), failed.clone());
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            if !a.swap(true, Ordering::Relaxed) {
                eprintln!("The graphics card gave up: {e}");
            }
        }));
        device.set_device_lost_callback(move |_, _| b.store(true, Ordering::Relaxed));
        Some((Card { name: about.name, device, queue, failed }, adapter))
    }

    /// Still fit for work?
    pub fn ok(&self) -> bool {
        !self.failed.load(Ordering::Relaxed)
    }
}

/// Things that are just numbers in a row, with no gaps between them.
///
/// # Safety
/// Every byte of a value has to be set, padding included.
pub unsafe trait Flat: Copy {}
unsafe impl Flat for u32 {}
unsafe impl Flat for [u32; 4] {}

pub fn bytes<T: Flat>(v: &[T]) -> &[u8] {
    // Safety: that is what `Flat` promises.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

/// A buffer that grows when more has to fit.
pub struct Store {
    pub buf: wgpu::Buffer,
    usage: wgpu::BufferUsages,
}

impl Store {
    pub fn new(card: &Card, usage: wgpu::BufferUsages, size: u64) -> Store {
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        Store { buf: Store::make(card, usage, size), usage }
    }

    fn make(card: &Card, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
        card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: size.max(256).next_multiple_of(16), usage, mapped_at_creation: false })
    }

    /// Make room. Whatever was in there is lost if there wasn't enough.
    pub fn fit(&mut self, card: &Card, size: u64) -> bool {
        let grow = self.buf.size() < size;
        if grow {
            self.buf = Store::make(card, self.usage, size + size / 2);
        }
        grow
    }

    pub fn put<T: Flat>(&mut self, card: &Card, v: &[T]) {
        let b = bytes(v);
        self.fit(card, b.len() as u64);
        if !b.is_empty() {
            card.queue.write_buffer(&self.buf, 0, b);
        }
    }
}
