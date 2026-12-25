//! A tiny fork-join thread pool. Used for narrowphase, drawing and texture generation.
//!
//! On platforms without threads (the browser build) everything simply runs inline.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::*};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

/// Microseconds since start-up. Always 0 where there is no clock.
pub fn now_us() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: OnceLock<std::time::Instant> = OnceLock::new();
        return START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1e6;
    }
    #[allow(unreachable_code)]
    0.0
}

struct Job {
    /// Only dereferenced while the submitting call is still on the stack; see `run`.
    f: *const (dyn Fn(usize) + Sync),
    n: usize,
    next: AtomicUsize,
    left: AtomicUsize,
    failed: AtomicBool,
}
// Safety: `f` points at a `Sync` closure and is only used while it is alive.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    /// Take tasks until there are none. A task index is only handed out once, and `par_for` does
    /// not return until every handed-out task has finished, so `f` is valid whenever it is used.
    fn run(&self) {
        loop {
            let i = self.next.fetch_add(1, Relaxed);
            if i >= self.n {
                return;
            }
            // A task that panics still counts as finished, or everybody would wait for ever.
            let task = std::panic::AssertUnwindSafe(|| unsafe { (*self.f)(i) });
            if std::panic::catch_unwind(task).is_err() {
                self.failed.store(true, Relaxed);
            }
            self.left.fetch_sub(1, Release);
        }
    }
}

struct Pool {
    epoch: AtomicU32,
    slot: Mutex<Option<Arc<Job>>>,
    wake: Condvar,
    submit: Mutex<()>,
    threads: usize,
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn pool() -> &'static Pool {
    static POOL: OnceLock<&'static Pool> = OnceLock::new();
    POOL.get_or_init(|| {
        let cores = if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) };
        // Past a handful of threads, waking them costs more than they bring.
        let threads = (cores / 2).clamp(1, 8) - 1;
        let p: &'static Pool = Box::leak(Box::new(Pool {
            epoch: AtomicU32::new(0),
            slot: Mutex::new(None),
            wake: Condvar::new(),
            submit: Mutex::new(()),
            threads,
        }));
        #[cfg(not(target_arch = "wasm32"))]
        for i in 0..threads {
            let _ = std::thread::Builder::new().name(format!("squash-{i}")).spawn(move || worker(p));
        }
        p
    })
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn worker(p: &'static Pool) {
    BUSY.with(|b| b.set(true));
    let mut seen = 0;
    loop {
        let mut spins = 0;
        while p.epoch.load(Acquire) == seen {
            spins += 1;
            if spins < 1500 {
                std::hint::spin_loop();
            } else {
                let mut g = p.slot.lock().unwrap();
                while p.epoch.load(Acquire) == seen {
                    g = p.wake.wait(g).unwrap();
                }
            }
        }
        let job = {
            let g = p.slot.lock().unwrap();
            seen = p.epoch.load(Acquire);
            g.clone()
        };
        if let Some(j) = job {
            j.run();
        }
    }
}

/// How many threads take part in parallel work, including the caller.
pub fn threads() -> usize {
    pool().threads + 1
}

/// Call `f(0)` to `f(n - 1)`, spread over the pool. Returns when all are done.
pub fn par_for(n: usize, f: &(dyn Fn(usize) + Sync)) {
    let p = pool();
    if n <= 1 || p.threads == 0 || BUSY.with(|b| b.get()) {
        (0..n).for_each(f);
        return;
    }
    let Ok(_one_at_a_time) = p.submit.try_lock() else {
        (0..n).for_each(f);
        return;
    };
    // Safety: erases the lifetime of `f`. We wait below until no task can still be using it.
    let f: *const (dyn Fn(usize) + Sync) = unsafe { std::mem::transmute(f as *const (dyn Fn(usize) + Sync + '_)) };
    let job = Arc::new(Job { f, n, next: AtomicUsize::new(0), left: AtomicUsize::new(n), failed: AtomicBool::new(false) });
    *p.slot.lock().unwrap() = Some(job.clone());
    p.epoch.fetch_add(1, Release);
    p.wake.notify_all();
    job.run();
    let mut spins = 0u32;
    while job.left.load(Acquire) != 0 {
        spins += 1;
        if spins < 20_000 {
            std::hint::spin_loop();
        } else {
            std::thread::yield_now();
        }
    }
    if job.failed.load(Relaxed) {
        panic!("a task of a parallel loop failed");
    }
}

/// Process a slice in chunks and collect the results in order.
pub fn map_chunks<T: Sync, R: Send>(items: &[T], size: usize, f: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let n = items.len().div_ceil(size);
    let slots: Vec<Mutex<Option<R>>> = (0..n).map(|_| Mutex::new(None)).collect();
    par_for(n, &|i| {
        let r = f(&items[i * size..((i + 1) * size).min(items.len())]);
        *slots[i].lock().unwrap() = Some(r);
    });
    slots.into_iter().map(|s| s.into_inner().unwrap().unwrap()).collect()
}

/// Split `0..n` into ranges of `size` and collect the results in order.
pub fn map_ranges<R: Send>(n: usize, size: usize, f: impl Fn(std::ops::Range<usize>) -> R + Sync) -> Vec<R> {
    let slots: Vec<Mutex<Option<R>>> = (0..n.div_ceil(size)).map(|_| Mutex::new(None)).collect();
    par_for(slots.len(), &|i| {
        let r = f(i * size..((i + 1) * size).min(n));
        *slots[i].lock().unwrap() = Some(r);
    });
    slots.into_iter().map(|s| s.into_inner().unwrap().unwrap()).collect()
}

/// A raw pointer that may cross threads. The user promises that tasks touch disjoint parts.
pub struct Shared<T>(pub *mut T);
unsafe impl<T> Send for Shared<T> {}
unsafe impl<T> Sync for Shared<T> {}
impl<T> Shared<T> {
    /// # Safety
    /// The range must be in bounds and not touched by any other task at the same time.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn slice(&self, at: usize, len: usize) -> &mut [T] {
        std::slice::from_raw_parts_mut(self.0.add(at), len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_task_runs_once() {
        for n in [0usize, 1, 2, 7, 1000] {
            let hits: Vec<AtomicUsize> = (0..n).map(|_| AtomicUsize::new(0)).collect();
            par_for(n, &|i| {
                hits[i].fetch_add(1, SeqCst);
            });
            assert!(hits.iter().all(|h| h.load(SeqCst) == 1));
        }
    }

    #[test]
    fn a_failing_task_fails_the_loop() {
        let done = AtomicUsize::new(0);
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_for(64, &|i| {
                assert!(i != 13, "on purpose");
                done.fetch_add(1, SeqCst);
            })
        }));
        assert!(run.is_err());
        // The pool is still there afterwards.
        par_for(64, &|_| {
            done.fetch_add(1, SeqCst);
        });
        assert!(done.load(SeqCst) >= 64);
    }

    #[test]
    fn chunks_keep_their_order() {
        let v: Vec<u32> = (0..10_000).collect();
        for _ in 0..50 {
            let out: Vec<u32> = map_chunks(&v, 37, |c| c.iter().map(|x| x * 2).collect::<Vec<_>>()).concat();
            assert!(out.iter().enumerate().all(|(i, &x)| x == i as u32 * 2));
        }
    }
}
