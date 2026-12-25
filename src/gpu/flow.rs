//! Moves liquids on a graphics card. See `phys::fluid::mill` for what goes there and what comes back.

use super::{Card, Flat, Store};
use squashbox_core::phys::fluid::mill::{Answer, Grain, Job, Knock, Mill, Rub, Stand, Stone};
use std::time::Duration;
use wgpu::BufferUsages as Use;

const SUB: usize = 3;
const HEAD: u64 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
struct Globals {
    gravity: [f32; 2],
    h: f32,
    tick: u32,
    cols: i32,
    top: i32,
    end: i32,
    run: u32,
    yards: [i32; 2],
    s: u32,
    rubs: u32,
    knocks: u32,
    rows: i32,
    spare: [u32; 2],
}

// Safety: all of them are rows of numbers of four bytes each.
unsafe impl Flat for Globals {}
unsafe impl Flat for Grain {}
unsafe impl Flat for Stone {}
unsafe impl Flat for Stand {}
unsafe impl Flat for Rub {}
unsafe impl Flat for Knock {}
unsafe impl Flat for [f32; 2] {}
unsafe impl Flat for [f32; 4] {}
unsafe impl Flat for [f32; 12] {}

const NAMES: [&str; 6] = ["drift", "crowd", "shove", "settle", "blend", "blended"];

pub struct Pump {
    card: Card,
    layout: wgpu::BindGroupLayout,
    pipes: Vec<wgpu::ComputePipeline>,
    globals: Vec<Store>,
    first: Store,
    start: Store,
    run: Store,
    now: Store,
    to: Store,
    next: Store,
    stones: Store,
    stands: Store,
    yards: Store,
    flows: Store,
    rubs: Store,
    knocks: Store,
    /// Where the card leaves its answer.
    tray: wgpu::Buffer,
    /// How many rubs and knocks to expect, going by the last time.
    guess: (u64, u64),
}

impl Pump {
    pub fn new(card: Card) -> Option<Pump> {
        let d = &card.device;
        if d.limits().max_storage_buffers_per_shader_stage < 12 {
            return None;
        }
        let entries: Vec<_> = (0..13u32)
            .map(|i| wgpu::BindGroupLayoutEntry {
                binding: i,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: match i {
                        0 => wgpu::BufferBindingType::Uniform,
                        4..=6 | 11 | 12 => wgpu::BufferBindingType::Storage { read_only: false },
                        _ => wgpu::BufferBindingType::Storage { read_only: true },
                    },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            })
            .collect();
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries });
        let whole = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("flow.wgsl").into()) });
        #[cfg(test)]
        for m in super::wait(module.get_compilation_info()).map(|i| i.messages).unwrap_or_default() {
            println!("flow.wgsl {:?}: {}", m.location.map(|l| (l.line_number, l.line_position)), m.message);
        }
        let pipes = NAMES.iter().map(|n| d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: Some(&whole), module: &module, entry_point: Some(n), compilation_options: Default::default(), cache: None })).collect();
        let store = |more| Store::new(&card, Use::STORAGE | more, 1 << 16);
        let no = Use::empty();
        let (first, start, run, to, next) = (store(no), store(no), store(no), store(no), store(no));
        let (stones, stands, yards, flows) = (store(no), store(no), store(no), store(no));
        let (now, rubs, knocks) = (store(Use::COPY_SRC), store(Use::COPY_SRC), store(Use::COPY_SRC));
        let globals = (0..SUB).map(|_| Store::new(&card, Use::UNIFORM, 256)).collect();
        let tray = tray(&card, 1 << 20);
        if !card.ok() {
            return None;
        }
        Some(Pump { layout, pipes, globals, first, start, run, now, to, next, stones, stands, yards, flows, rubs, knocks, tray, guess: (1024, 1024), card })
    }

    /// Fetch these parts of the card's memory, one after the other.
    fn fetch(&mut self, mut enc: wgpu::CommandEncoder, parts: [(u64, u64); 3], mut f: impl FnMut(&[u8])) -> bool {
        let need: u64 = parts.iter().map(|p| p.1).sum();
        if self.tray.size() < need {
            self.tray = tray(&self.card, need + need / 2);
        }
        let mut at = 0;
        for (b, (from, n)) in [&self.now, &self.rubs, &self.knocks].into_iter().zip(parts) {
            if n > 0 {
                enc.copy_buffer_to_buffer(&b.buf, from, &self.tray, at, n);
            }
            at += n;
        }
        let sent = self.card.queue.submit([enc.finish()]);
        let good = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let tell = good.clone();
        self.tray.map_async(wgpu::MapMode::Read, 0..need, move |r| tell.store(r.is_ok(), std::sync::atomic::Ordering::Relaxed));
        // Never hang if the card does.
        let done = self.card.device.poll(wgpu::PollType::Wait { submission_index: sent, timeout: Some(Duration::from_secs(2)) }).is_ok();
        if !done || !good.load(std::sync::atomic::Ordering::Relaxed) || !self.card.ok() {
            return false;
        }
        let Ok(view) = self.tray.get_mapped_range(0..need) else { return false };
        f(&view);
        drop(view);
        self.tray.unmap();
        true
    }
}

fn tray(card: &Card, size: u64) -> wgpu::Buffer {
    card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: size.next_multiple_of(16), usage: Use::MAP_READ | Use::COPY_DST, mapped_at_creation: false })
}

/// Add what lies in `b` to a list.
fn read<T: Flat>(b: &[u8], to: &mut Vec<T>) {
    let n = b.len() / std::mem::size_of::<T>();
    to.reserve(n);
    // Safety: there is room for all of it, and any numbers make a `T`.
    unsafe {
        std::ptr::copy_nonoverlapping(b.as_ptr(), to.as_mut_ptr().add(to.len()).cast(), n * std::mem::size_of::<T>());
        to.set_len(to.len() + n);
    }
}

impl Mill for Pump {
    fn turn(&mut self, job: &Job, out: &mut Answer) -> bool {
        if !self.card.ok() {
            return false;
        }
        let (n, run) = (job.grains.len() as u64, job.run.len() as u64);
        let c = self.card.clone();
        // Room for everything that could reasonably happen in one tick.
        let (rubs, knocks) = (run * 3 + 4096, run * 3 + 4096);
        let most = c.device.limits().max_storage_buffer_binding_size;
        let groups = run.div_ceil(64) as u32;
        if n * 48 * 2 > most || rubs * 64 * 2 > most || groups > c.device.limits().max_compute_workgroups_per_dimension {
            return false;
        }
        let first: Vec<[f32; 2]> = job.grains.iter().map(|g| [g.p.x, g.p.y]).collect();
        let to: Vec<[f32; 4]> = job.grains.iter().map(|g| [g.p.x, g.p.y, g.rho, g.near]).collect();
        let flows: Vec<[f32; 12]> = job.flows.iter().map(|f| [f.mass, f.thick, f.stiff, f.stiffen, f.grip, f.cling, f.pull, f.blend, f32::from_bits(f.sticky as u32), 0.0, 0.0, 0.0]).collect();
        self.first.put(&c, &first);
        self.start.put(&c, &job.start);
        self.run.put(&c, &job.run);
        self.now.put(&c, &job.grains);
        self.to.put(&c, &to);
        self.next.fit(&c, n * 48);
        self.stones.put(&c, &job.stones);
        self.stands.put(&c, &job.poses);
        self.yards.put(&c, &job.stones_in);
        self.flows.put(&c, &flows);
        self.rubs.fit(&c, HEAD + rubs * 64);
        self.knocks.fit(&c, HEAD + knocks * 16);
        self.rubs.put(&c, &[0u32; 4]);
        self.knocks.put(&c, &[0u32; 4]);
        let mut groups_of = Vec::new();
        for s in 0..SUB {
            let g = Globals { gravity: [job.gravity.x, job.gravity.y], h: job.h, tick: job.tick, cols: job.cols, top: job.top, end: job.end, run: run as u32, yards: [job.yards.0, job.yards.1], s: s as u32, rubs: rubs as u32, knocks: knocks as u32, rows: 0, spare: [0; 2] };
            self.globals[s].put(&c, &[g]);
            let all = [&self.globals[s], &self.first, &self.start, &self.run, &self.now, &self.to, &self.next, &self.stones, &self.stands, &self.yards, &self.flows, &self.rubs, &self.knocks];
            let entries: Vec<_> = all.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.buf.as_entire_binding() }).collect();
            groups_of.push(c.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.layout, entries: &entries }));
        }
        let mut enc = c.device.create_command_encoder(&Default::default());
        {
            let mut p = enc.begin_compute_pass(&Default::default());
            // Colours first: they go by where everything was at the start.
            let mut order: Vec<(usize, usize)> = Vec::new();
            if job.tick % 2 == 0 {
                order.extend([(0, 4), (0, 5)]);
            }
            for s in 0..SUB {
                order.extend([(s, 0), (s, 1), (s, 2), (s, 3)]);
            }
            for (s, k) in order {
                p.set_bind_group(0, &groups_of[s], &[]);
                p.set_pipeline(&self.pipes[k]);
                p.dispatch_workgroups(groups, 1, 1);
            }
        }
        out.grains.clear();
        out.rubs.clear();
        out.knocks.clear();
        let (a, b) = (self.guess.0.min(rubs), self.guess.1.min(knocks));
        let mut found = (0u64, 0u64);
        let ok = self.fetch(enc, [(0, n * 48), (0, HEAD + a * 64), (0, HEAD + b * 16)], |v| {
            let (g, rest) = v.split_at((n * 48) as usize);
            let (r, k) = rest.split_at((HEAD + a * 64) as usize);
            let count = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u64;
            found = (count(r), count(k));
            read(g, &mut out.grains);
            read(&r[HEAD as usize..][..(found.0.min(a) * 64) as usize], &mut out.rubs);
            read(&k[HEAD as usize..][..(found.1.min(b) * 16) as usize], &mut out.knocks);
        });
        if !ok || found.0 > rubs || found.1 > knocks {
            return false;
        }
        if found.0 > a || found.1 > b {
            // More than expected: go back for the rest.
            let (x, y) = ((found.0 - found.0.min(a)) * 64, (found.1 - found.1.min(b)) * 16);
            let enc = c.device.create_command_encoder(&Default::default());
            let ok = self.fetch(enc, [(0, 0), (HEAD + a * 64, x), (HEAD + b * 16, y)], |v| {
                let (r, k) = v.split_at(x as usize);
                read(r, &mut out.rubs);
                read(k, &mut out.knocks);
            });
            if !ok {
                return false;
            }
        }
        self.guess = (found.0 + found.0 / 2 + 1024, found.1 + found.1 / 2 + 1024);
        true
    }
}
