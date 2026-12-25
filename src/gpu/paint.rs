//! Paints the same picture as `gfx::view`, on a graphics card.

use super::{Card, Flat, Store};
use squashbox_core::gfx::canvas::Canvas;
use squashbox_core::gfx::pix::{lit, mix};
use squashbox_core::gfx::terrain::{Chunk, CHUNK};
use squashbox_core::gfx::view::{id, Brush, Depths, Fit, Op, Scene, ABOVE};
use squashbox_core::math::*;
use std::collections::HashMap;
use wgpu::{BufferUsages as Use, TextureFormat as Format};

const PX: Format = Format::Rg32Uint;
const SOFT: Format = Format::Rgba16Float;
const DONE: Format = Format::Rgba8Unorm;
const OPEN: Format = Format::Depth32Float;

/// Numbers per square of the map: its pixels, and one bit each for what is solid.
const SLOT: usize = (CHUNK * CHUNK) as usize + 128;

#[repr(C)]
#[derive(Clone, Copy)]
struct Globals {
    cam: [i32; 2],
    size: [i32; 2],
    light: [i32; 2],
    window: [i32; 2],
    off: [f32; 2],
    inv: f32,
    time: f32,
    ambient: [f32; 4],
    sky: [f32; 4],
    ui: [i32; 2],
    ui_scale: i32,
    hover: u32,
    squares: [i32; 4],
    rows: [i32; 4],
    deep: [i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Thing {
    p: [f32; 2],
    org: [f32; 2],
    rot: [f32; 2],
    dim: [f32; 2],
    /// Kind, id, first pixel, colour.
    what: [u32; 4],
    wash: [u32; 2],
}

const SPRITE: u32 = 0;
const DISC: u32 = 1;
const BOX: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
struct Drop {
    p: [f32; 2],
    c: u32,
    look: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Lamp {
    p: [f32; 4],
    c: [f32; 3],
}

// Safety: all of them are rows of numbers of four bytes each.
unsafe impl Flat for Globals {}
unsafe impl Flat for Thing {}
unsafe impl Flat for Drop {}
unsafe impl Flat for Lamp {}

/// What to draw next, in order.
#[derive(Clone, Copy, PartialEq)]
enum Run {
    Plain(u32, u32),
    /// Glows, and only counts as something where nothing was before.
    Keep(u32, u32),
    Pool(u32),
}

struct Target {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
}

/// Everything as large as the view.
struct Sized {
    size: (i32, i32),
    px: Target,
    under: Target,
    open: Target,
    one: Target,
    two: Target,
    light: Target,
    done: Target,
    /// What the passes read: for liquid and pools, for the light, and for the window.
    below: wgpu::BindGroup,
    lit: wgpu::BindGroup,
    last: wgpu::BindGroup,
}

struct Pipes {
    behind: wgpu::RenderPipeline,
    front: wgpu::RenderPipeline,
    drop: wgpu::RenderPipeline,
    liquid: wgpu::RenderPipeline,
    plain: wgpu::RenderPipeline,
    colour: wgpu::RenderPipeline,
    ids: wgpu::RenderPipeline,
    pool: wgpu::RenderPipeline,
    lamp: wgpu::RenderPipeline,
    room: wgpu::RenderPipeline,
    finish: wgpu::RenderPipeline,
    present: wgpu::RenderPipeline,
}

/// Squares of the map that are on the card already, by their stamp and layer.
#[derive(Default)]
struct Squares {
    at: HashMap<(u32, u8), (u32, u32)>,
    free: Vec<u32>,
    room: u32,
}

pub struct Easel {
    pub card: Card,
    surface: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>,
    /// Without a window the picture ends up in here.
    page: Option<Target>,
    page_size: (usize, usize),
    pipes: Pipes,
    data_layout: wgpu::BindGroupLayout,
    tex_layout: wgpu::BindGroupLayout,
    sized: Option<Sized>,
    globals: Store,
    back: Store,
    back_stamp: u32,
    layers: Store,
    land: Store,
    squares: Squares,
    table: Store,
    sprites: Store,
    ui: Store,
    depths: Store,
    pools: Store,
    things: Store,
    drops: Store,
    lamps: Store,
    tick: u32,
    /// Reused from picture to picture.
    px: Vec<u32>,
    list: Vec<Thing>,
}

impl Easel {
    /// For a window, or for nobody in particular.
    pub fn new(target: Option<wgpu::SurfaceTarget<'static>>) -> Option<Easel> {
        let instance = super::instance();
        let surface = match target {
            Some(t) => Some(instance.create_surface(t).ok()?),
            None => None,
        };
        let (card, adapter) = Card::find(&instance, surface.as_ref())?;
        let surface = match surface {
            None => None,
            Some(s) => {
                let can = s.get_capabilities(&adapter);
                // Colours are handed over as they are, so nothing may bend them on the way.
                let format = [Format::Bgra8Unorm, Format::Rgba8Unorm].into_iter().find(|f| can.formats.contains(f))?;
                // Somebody else keeps time, so don't wait here.
                let present_mode = if can.present_modes.contains(&wgpu::PresentMode::Mailbox) { wgpu::PresentMode::Mailbox } else { wgpu::PresentMode::Fifo };
                let how = wgpu::SurfaceConfiguration {
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    format,
                    color_space: Default::default(),
                    width: 0,
                    height: 0,
                    present_mode,
                    desired_maximum_frame_latency: 1,
                    alpha_mode: can.alpha_modes.iter().copied().find(|a| *a == wgpu::CompositeAlphaMode::Opaque).unwrap_or(wgpu::CompositeAlphaMode::Auto),
                    view_formats: Vec::new(),
                };
                Some((s, how))
            }
        };
        let d = &card.device;
        let stages = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let data: Vec<wgpu::BindGroupLayoutEntry> = (0..9)
            .map(|i| wgpu::BindGroupLayoutEntry {
                binding: i,
                visibility: stages,
                ty: wgpu::BindingType::Buffer { ty: if i == 0 { wgpu::BufferBindingType::Uniform } else { wgpu::BufferBindingType::Storage { read_only: true } }, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            })
            .collect();
        let tex: Vec<wgpu::BindGroupLayoutEntry> = (0..3)
            .map(|i| wgpu::BindGroupLayoutEntry {
                binding: i,
                visibility: stages,
                ty: wgpu::BindingType::Texture { sample_type: if i == 0 { wgpu::TextureSampleType::Uint } else { wgpu::TextureSampleType::Float { filterable: false } }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            })
            .collect();
        let data_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &data });
        let tex_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &tex });
        let pipes = Pipes::new(d, &data_layout, &tex_layout, surface.as_ref().map_or(DONE, |s| s.1.format));
        let store = |n| Store::new(&card, Use::STORAGE, n);
        let row = || Store::new(&card, Use::VERTEX, 65_536);
        Some(Easel {
            surface,
            page: None,
            page_size: (0, 0),
            pipes,
            data_layout,
            tex_layout,
            sized: None,
            globals: Store::new(&card, Use::UNIFORM, 256),
            back: store(256),
            back_stamp: 0,
            layers: store(1024),
            land: store(256),
            squares: Squares::default(),
            table: store(16_384),
            sprites: store(1 << 20),
            ui: store(1 << 20),
            depths: store(1 << 16),
            pools: store(1 << 16),
            things: row(),
            drops: row(),
            lamps: row(),
            tick: 0,
            px: Vec::new(),
            list: Vec::new(),
            card,
        })
    }

    fn resize(&mut self, size: (i32, i32)) {
        if self.sized.as_ref().is_some_and(|s| s.size == size) {
            return;
        }
        let d = &self.card.device;
        let draw = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let read = wgpu::TextureUsages::TEXTURE_BINDING;
        let (w, h) = size;
        let make = |w: i32, h: i32, format, usage| target(d, w as u32, h as u32, format, usage);
        let px = make(w, h, PX, draw | read | wgpu::TextureUsages::COPY_SRC);
        let under = make(w, h, PX, read | wgpu::TextureUsages::COPY_DST);
        let open = make(w, h, OPEN, draw);
        let (one, two) = (make(w + 4, h + 4, SOFT, draw | read), make(w + 4, h + 4, SOFT, draw | read));
        let light = make(w / 4 + 3, h / 4 + 3, SOFT, draw | read);
        let done = make(w, h, DONE, draw | read);
        let group = |a: &Target, b: &Target, c: &Target| {
            let entries: Vec<_> = [a, b, c].iter().enumerate().map(|(i, t)| wgpu::BindGroupEntry { binding: i as u32, resource: wgpu::BindingResource::TextureView(&t.view) }).collect();
            d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.tex_layout, entries: &entries })
        };
        let (below, lit, last) = (group(&under, &one, &two), group(&px, &light, &light), group(&under, &done, &done));
        self.sized = Some(Sized { size, px, under, open, one, two, light, done, below, lit, last });
    }

    /// The part of the map in view, and one more square around it. Returns where it starts and how
    /// many squares there are.
    fn send_land(&mut self, s: &Scene, size: (i32, i32)) -> [i32; 4] {
        let (cx, cy) = (s.cam.x as i32, s.cam.y as i32);
        let (x0, y0) = (cx.div_euclid(CHUNK) - 1, cy.div_euclid(CHUNK) - 1);
        let (nx, ny) = ((cx + size.0).div_euclid(CHUNK) + 2 - x0, (cy + size.1).div_euclid(CHUNK) + 2 - y0);
        // At worst every square has all of its layers.
        let need = (nx * ny) as u32 * 3;
        if self.squares.room < need {
            let room = need * 2;
            self.land.fit(&self.card, room as u64 * SLOT as u64 * 4);
            self.squares = Squares { at: HashMap::new(), free: (0..room).rev().collect(), room };
        }
        self.tick = self.tick.wrapping_add(1);
        let mut table = Vec::with_capacity((nx * ny) as usize);
        for y in y0..y0 + ny {
            for x in x0..x0 + nx {
                let Some(c) = s.land.chunk(x, y) else {
                    table.push([0u32; 4]);
                    continue;
                };
                let hard = c.solid.iter().any(|&r| r != 0);
                let mut e = [0u32; 4];
                for (k, l) in [&c.back, &c.col, &c.front].into_iter().enumerate() {
                    if l.is_some() || (k == 1 && hard) {
                        let slot = self.slot(c, k as u8, l.as_deref());
                        e[k] = if l.is_some() { slot + 1 } else { 0 };
                        if k == 1 && hard {
                            e[3] = slot + (CHUNK * CHUNK) as u32 + 1;
                        }
                    }
                }
                table.push(e);
            }
        }
        self.table.put(&self.card, &table);
        [x0, y0, nx, ny]
    }

    /// Where a layer of a square is kept. Sends it over if it isn't there yet.
    fn slot(&mut self, c: &Chunk, layer: u8, px: Option<&[u32]>) -> u32 {
        let tick = self.tick;
        if let Some(e) = self.squares.at.get_mut(&(c.stamp, layer)) {
            e.1 = tick;
            return e.0 * SLOT as u32;
        }
        if self.squares.free.is_empty() {
            // Forget whatever isn't in sight.
            let Squares { at, free, .. } = &mut self.squares;
            at.retain(|_, e| {
                let keep = e.1 == tick;
                if !keep {
                    free.push(e.0);
                }
                keep
            });
        }
        let Some(n) = self.squares.free.pop() else { return 0 };
        self.squares.at.insert((c.stamp, layer), (n, tick));
        self.px.clear();
        match px {
            Some(p) => self.px.extend_from_slice(p),
            None => self.px.resize((CHUNK * CHUNK) as usize, 0),
        }
        if layer == 1 {
            self.px.extend(c.solid.iter().flat_map(|r| [*r as u32, (*r >> 32) as u32]));
        }
        self.card.queue.write_buffer(&self.land.buf, n as u64 * SLOT as u64 * 4, super::bytes(&self.px));
        n * SLOT as u32
    }

    /// The layers of the backdrop and where each of them is right now.
    fn send_back(&mut self, s: &Scene, (w, h): (i32, i32)) -> [i32; 4] {
        let b = s.back;
        if self.back_stamp != b.stamp {
            self.back_stamp = b.stamp;
            self.px.clear();
            self.px.extend(b.sky.iter().flatten());
            for l in &b.layers {
                self.px.extend_from_slice(&l.px);
            }
            self.back.put(&self.card, &self.px);
        }
        let mid = v2(s.cam.x + w as f32 * 0.5, s.cam.y + h as f32 * 0.5);
        let mut at = b.sky.len() as u32 * 4;
        let mut all: Vec<[u32; 4]> = Vec::new();
        for l in &b.layers {
            let y = -(h / 2) - ((b.horizon - mid.y) * l.depth).round() as i32 - l.top;
            let x = match l.once {
                Some(across) => l.w / 2 - (w as f32 * across - (mid.x - 3000.0) * l.depth) as i32,
                None => ((mid.x * l.depth + s.time * l.drift).floor() as i32 - w / 2).rem_euclid(l.w),
            };
            all.push([at, l.w as u32, l.h as u32, y as u32]);
            all.push([x as u32, l.wall as u32, l.once.is_some() as u32, l.under]);
            at += l.px.len() as u32;
        }
        self.layers.put(&self.card, &all);
        let top = -(h / 2) + ((mid.y - b.horizon) * 0.06) as i32 + b.sky_base;
        [b.sky.len() as i32, top, b.layers.len() as i32, 0]
    }

    /// Everything that is drawn one after the other.
    fn send_things(&mut self, s: &Scene, (w, h): (i32, i32)) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        let mut pools: Vec<u32> = Vec::new();
        let count = s.ops.iter().filter(|o| matches!(o, Op::Water { .. })).count();
        pools.resize(count * 16, 0);
        // Many things share a picture. It is lent to us for as long as this takes, so its address
        // says which one it is.
        let mut seen: HashMap<*const u32, u32> = HashMap::new();
        self.px.clear();
        self.list.clear();
        let list = &mut self.list;
        let mut next_pool = 0;
        let add = |runs: &mut Vec<Run>, list: &mut Vec<Thing>, t: Thing, keep: bool| {
            let n = list.len() as u32;
            list.push(t);
            match runs.last_mut() {
                Some(Run::Plain(_, b)) if !keep => *b = n + 1,
                Some(Run::Keep(_, b)) if keep => *b = n + 1,
                _ => runs.push(if keep { Run::Keep(n, n + 1) } else { Run::Plain(n, n + 1) }),
            }
        };
        let square = |x: i32, y: i32, size: i32, c: u32| Thing { p: [x as f32, y as f32], org: [0.0; 2], rot: [0.0; 2], dim: [size as f32; 2], what: [BOX, id::AIR as u32, 0, c], wash: [0; 2] };
        for op in s.ops {
            match *op {
                Op::Spr { s: spr, p, org, mut rot, id, tint, amount, glow } => {
                    // Tiny tilts look like glitches, so straighten them.
                    if rot.s.abs() < 0.016 {
                        rot = Rot { c: rot.c.signum(), s: 0.0 };
                    } else if rot.c.abs() < 0.016 {
                        rot = Rot { c: 0.0, s: rot.s.signum() };
                    }
                    let p = p - s.cam;
                    let far = (spr.w.abs() + spr.h.abs()) as f32 + org.len();
                    if p.x < -far || p.y < -far || p.x > w as f32 + far || p.y > h as f32 + far || spr.col.is_empty() {
                        continue;
                    }
                    let px = &mut self.px;
                    let at = *seen.entry(spr.col.as_ptr()).or_insert_with(|| {
                        px.extend_from_slice(&spr.col);
                        (px.len() - spr.col.len()) as u32
                    });
                    add(&mut runs, list, Thing { p: [p.x, p.y], org: [org.x, org.y], rot: [rot.c, rot.s], dim: [spr.w as f32, spr.h as f32], what: [SPRITE, id as u32, at, tint], wash: [amount as u32, glow as u32] }, false);
                }
                Op::Puff { p, r, c, fill } | Op::Ring { p, r, c, fill, .. } => {
                    let inner = if let Op::Ring { thick, .. } = *op { (r - thick).max(0.0) } else { 0.0 };
                    let p = p - s.cam;
                    if p.x + r < 0.0 || p.y + r < 0.0 || p.x - r > w as f32 || p.y - r > h as f32 {
                        continue;
                    }
                    add(&mut runs, list, Thing { p: [p.x, p.y], org: [r, inner], rot: [fill, 0.0], dim: [0.0; 2], what: [DISC, id::AIR as u32, 0, c], wash: [0; 2] }, c >> 24 > 0);
                }
                Op::Line { a, b, c, wide } => {
                    let (a, b) = (a - s.cam, b - s.cam);
                    let d = b - a;
                    let n = d.x.abs().max(d.y.abs()).ceil().max(1.0);
                    // Only walk the part of the line in sight.
                    let (mut t0, mut t1) = (0.0f32, 1.0f32);
                    for (o, d, m) in [(a.x, d.x, w), (a.y, d.y, h)] {
                        let (lo, hi) = (-wide as f32 - 1.0, (m + wide) as f32 + 1.0);
                        if d.abs() > 1e-6 {
                            let (p, q) = ((lo - o) / d, (hi - o) / d);
                            t0 = t0.max(p.min(q));
                            t1 = t1.min(p.max(q));
                        } else if o < lo || o > hi {
                            t1 = -1.0;
                        }
                    }
                    if t0 > t1 {
                        continue;
                    }
                    for k in (t0 * n).floor() as i32..=(t1 * n).ceil() as i32 {
                        let p = a + d * (k as f32 / n);
                        add(&mut runs, list, square(p.x.floor() as i32 - wide / 2, p.y.floor() as i32 - wide / 2, wide, c), false);
                    }
                }
                Op::Water { x0, x1, top, bottom, waves, c, look, dry } => {
                    let k = next_pool * 16;
                    next_pool += 1;
                    if waves.len() < 2 {
                        continue;
                    }
                    let shine = if look.clear > 0.9 { lit(0xd8f0f6, 50) } else { lit(mix(c, 0xffffff, 0.45), look.glow.max(50) as u32) };
                    let at = pools.len() as u32;
                    pools.extend(waves.iter().map(|v| v.0.to_bits()));
                    let first = pools.len();
                    pools.resize(first + dry.len() * 10, 0);
                    for (i, d) in dry.iter().enumerate() {
                        let rows = pools.len() as u32;
                        pools.extend(d.rows.iter().flat_map(|r| [r.0 as u32, r.1 as u32]));
                        let e = [d.p.x.to_bits(), d.p.y.to_bits(), d.rot.c.to_bits(), d.rot.s.to_bits(), d.org.x.to_bits(), d.org.y.to_bits(), d.rim as u32, d.rows.len() as u32, rows, d.reach.to_bits()];
                        pools[first + i * 10..first + i * 10 + 10].copy_from_slice(&e);
                    }
                    let (x0, x1, top, bottom) = (x0 - s.cam.x, x1 - s.cam.x, top - s.cam.y, bottom - s.cam.y);
                    let head = [x0.to_bits(), x1.to_bits(), top.to_bits(), bottom.to_bits(), c, look.clear.to_bits(), look.glow as u32, look.molten as u32, at, waves.len() as u32, first as u32, dry.len() as u32, shine];
                    pools[k..k + head.len()].copy_from_slice(&head);
                    runs.push(Run::Pool((k / 16) as u32));
                }
            }
        }
        for d in s.dots {
            let (x, y) = ((d.p.x - s.cam.x).floor() as i32, (d.p.y - s.cam.y).floor() as i32);
            if x >= -4 && x <= w + 4 && y >= -4 && y <= h + 4 {
                add(&mut runs, list, square(x - d.size / 2, y - d.size / 2, d.size, d.c), false);
            }
        }
        self.sprites.put(&self.card, &self.px);
        self.things.put(&self.card, &self.list);
        self.pools.put(&self.card, &pools);
        runs
    }

    /// The last picture, if there is no window.
    #[cfg(test)]
    pub fn read(&self) -> Vec<u32> {
        let (w, h) = (self.page_size.0 as u32, self.page_size.1 as u32);
        let row = (w * 4).next_multiple_of(256);
        let buf = self.card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: Use::MAP_READ | Use::COPY_DST, mapped_at_creation: false });
        let mut enc = self.card.device.create_command_encoder(&Default::default());
        let page = self.page.as_ref().expect("nothing painted yet");
        enc.copy_texture_to_buffer(page.tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, page.tex.size());
        self.card.queue.submit([enc.finish()]);
        buf.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
        self.card.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        let px = buf.get_mapped_range(..).unwrap();
        (0..h).flat_map(|y| (0..w).map(move |x| (y * row + x * 4) as usize)).map(|i| (px[i] as u32) << 16 | (px[i + 1] as u32) << 8 | px[i + 2] as u32).collect()
    }
}

fn target(d: &wgpu::Device, w: u32, h: u32, format: Format, usage: wgpu::TextureUsages) -> Target {
    let tex = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&Default::default());
    Target { tex, view }
}

fn attach(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
}

fn begin<'a>(enc: &'a mut wgpu::CommandEncoder, color: &[Option<wgpu::RenderPassColorAttachment>], open: Option<(&wgpu::TextureView, bool)>) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: color,
        depth_stencil_attachment: open.map(|(view, clear)| wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(0.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Brush for Easel {
    fn paint(&mut self, s: &Scene, size: (i32, i32), window: (usize, usize), fit: Fit, ui: &Canvas, ui_scale: usize) {
        if size.0 <= 0 || size.1 <= 0 {
            return;
        }
        // First of all, is there anything to paint on?
        let sheet = match &mut self.surface {
            Some((surface, how)) => {
                if (how.width, how.height) != (window.0 as u32, window.1 as u32) {
                    (how.width, how.height) = (window.0 as u32, window.1 as u32);
                    surface.configure(&self.card.device, how);
                }
                match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t) => Some(t),
                    wgpu::CurrentSurfaceTexture::Suboptimal(_) | wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                        // Set up afresh for the next picture.
                        (how.width, how.height) = (0, 0);
                        return;
                    }
                    _ => return,
                }
            }
            None => {
                if self.page_size != window {
                    self.page = Some(target(&self.card.device, window.0 as u32, window.1 as u32, DONE, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC));
                    self.page_size = window;
                }
                None
            }
        };
        self.resize(size);
        let squares = self.send_land(s, size);
        let rows = self.send_back(s, size);
        let runs = self.send_things(s, size);
        self.ui.put(&self.card, &ui.px);
        let deep = if s.blobs.is_empty() { [0; 4] } else {
            let d = Depths::new(s.blobs, s.cam, size.0, size.1);
            self.px.clear();
            self.px.extend(d.cells.iter().map(|&c| c as u32));
            self.depths.put(&self.card, &self.px);
            [d.w, d.h, ABOVE, 0]
        };
        let drops: Vec<Drop> = s.blobs.iter().map(|b| (b.p - s.cam, b)).filter(|(p, _)| p.x > -9.0 && p.y > -9.0 && p.x < size.0 as f32 + 9.0 && p.y < size.1 as f32 + 9.0).map(|(p, b)| Drop { p: [p.x, p.y], c: b.c, look: [b.clear, b.gloss] }).collect();
        self.drops.put(&self.card, &drops);
        let small = (size.0 / 4 + 3, size.1 / 4 + 3);
        let mut lamps: Vec<Lamp> = s
            .rooms
            .iter()
            .map(|(a, c)| {
                let (lo, hi) = ((a.lo - s.cam) * 0.25, (a.hi - s.cam) * 0.25);
                let at = |v: f32, m: i32| v.round().clamp(0.0, m as f32);
                Lamp { p: [at(lo.x, small.0), at(lo.y, small.1), at(hi.x, small.0), at(hi.y, small.1)], c: *c }
            })
            .collect();
        let rooms = lamps.len() as u32;
        lamps.extend(s.lights.iter().map(|l| ((l.p - s.cam) * 0.25, l.r * 0.25, l.c)).filter(|(p, r, _)| *r > 0.0 && p.x + r >= 0.0 && p.y + r >= 0.0 && p.x - r <= small.0 as f32 && p.y - r <= small.1 as f32).map(|(p, r, c)| Lamp { p: [p.x, p.y, r, 0.0], c }));
        self.lamps.put(&self.card, &lamps);
        let three = |c: [f32; 3]| [c[0], c[1], c[2], 0.0];
        let globals = Globals {
            cam: [s.cam.x as i32, s.cam.y as i32],
            size: [size.0, size.1],
            light: [small.0, small.1],
            window: [window.0 as i32, window.1 as i32],
            off: [fit.off.x, fit.off.y],
            inv: 1.0 / fit.zoom,
            time: s.time,
            ambient: three(s.ambient),
            sky: three(s.sky),
            ui: [ui.w, ui.h],
            ui_scale: ui_scale as i32,
            hover: s.hover as u32,
            squares,
            rows,
            deep,
        };
        self.globals.put(&self.card, &[globals]);

        let stores = [&self.globals, &self.back, &self.layers, &self.land, &self.table, &self.sprites, &self.ui, &self.depths, &self.pools];
        let entries: Vec<_> = stores.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.buf.as_entire_binding() }).collect();
        let data = self.card.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.data_layout, entries: &entries });
        let z = self.sized.as_ref().expect("just made");
        let all = wgpu::Extent3d { width: size.0 as u32, height: size.1 as u32, depth_or_array_layers: 1 };
        let mut enc = self.card.device.create_command_encoder(&Default::default());
        let clear = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        {
            let mut p = begin(&mut enc, &[attach(&z.px.view, clear)], Some((&z.open.view, true)));
            p.set_bind_group(0, &data, &[]);
            p.set_bind_group(1, &z.below, &[]);
            p.set_pipeline(&self.pipes.behind);
            p.draw(0..3, 0..1);
        }
        if !drops.is_empty() {
            {
                let mut p = begin(&mut enc, &[attach(&z.one.view, clear), attach(&z.two.view, clear)], None);
                p.set_bind_group(0, &data, &[]);
                p.set_pipeline(&self.pipes.drop);
                p.set_vertex_buffer(0, self.drops.buf.slice(..));
                p.draw(0..4, 0..drops.len() as u32);
            }
            enc.copy_texture_to_texture(z.px.tex.as_image_copy(), z.under.tex.as_image_copy(), all);
            let mut p = begin(&mut enc, &[attach(&z.px.view, wgpu::LoadOp::Load)], Some((&z.open.view, false)));
            p.set_bind_group(0, &data, &[]);
            p.set_bind_group(1, &z.below, &[]);
            p.set_pipeline(&self.pipes.liquid);
            p.draw(0..3, 0..1);
        }
        let mut k = 0;
        loop {
            // Pools tint what is behind them, so they need a copy of it.
            let pool = match runs.get(k) {
                Some(Run::Pool(n)) => {
                    enc.copy_texture_to_texture(z.px.tex.as_image_copy(), z.under.tex.as_image_copy(), all);
                    k += 1;
                    Some(*n)
                }
                _ => None,
            };
            let mut p = begin(&mut enc, &[attach(&z.px.view, wgpu::LoadOp::Load)], Some((&z.open.view, false)));
            p.set_bind_group(0, &data, &[]);
            p.set_bind_group(1, &z.below, &[]);
            if let Some(n) = pool {
                p.set_pipeline(&self.pipes.pool);
                p.draw(0..4, n..n + 1);
            }
            p.set_vertex_buffer(0, self.things.buf.slice(..));
            while let Some(run) = runs.get(k) {
                match *run {
                    Run::Plain(a, b) => {
                        p.set_pipeline(&self.pipes.plain);
                        p.draw(0..4, a..b);
                    }
                    Run::Keep(a, b) => {
                        p.set_pipeline(&self.pipes.colour);
                        p.draw(0..4, a..b);
                        p.set_pipeline(&self.pipes.ids);
                        p.draw(0..4, a..b);
                    }
                    Run::Pool(_) => break,
                }
                k += 1;
            }
            if k >= runs.len() {
                p.set_pipeline(&self.pipes.front);
                p.draw(0..3, 0..1);
                break;
            }
        }
        {
            let a = s.ambient;
            let mut p = begin(&mut enc, &[attach(&z.light.view, wgpu::LoadOp::Clear(wgpu::Color { r: a[0] as f64, g: a[1] as f64, b: a[2] as f64, a: 0.0 }))], None);
            p.set_bind_group(0, &data, &[]);
            p.set_vertex_buffer(0, self.lamps.buf.slice(..));
            p.set_pipeline(&self.pipes.room);
            p.draw(0..4, 0..rooms);
            p.set_pipeline(&self.pipes.lamp);
            p.draw(0..4, rooms..lamps.len() as u32);
        }
        {
            let mut p = begin(&mut enc, &[attach(&z.done.view, clear)], None);
            p.set_bind_group(0, &data, &[]);
            p.set_bind_group(1, &z.lit, &[]);
            p.set_pipeline(&self.pipes.finish);
            p.draw(0..3, 0..1);
        }
        let view = match &sheet {
            Some(t) => t.texture.create_view(&Default::default()),
            None => self.page.as_ref().expect("just made").tex.create_view(&Default::default()),
        };
        {
            let mut p = begin(&mut enc, &[attach(&view, clear)], None);
            p.set_bind_group(0, &data, &[]);
            p.set_bind_group(1, &z.last, &[]);
            p.set_pipeline(&self.pipes.present);
            p.draw(0..3, 0..1);
        }
        self.card.queue.submit([enc.finish()]);
        if let Some(t) = sheet {
            self.card.queue.present(t);
        }
    }
}

impl Pipes {
    fn new(d: &wgpu::Device, data: &wgpu::BindGroupLayout, tex: &wgpu::BindGroupLayout, window: Format) -> Pipes {
        use wgpu::VertexFormat::*;
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("paint.wgsl").into()) });
        let layout = |g: &[Option<&wgpu::BindGroupLayout>]| d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: g, immediate_size: 0 });
        let (both, bare) = (layout(&[Some(data), Some(tex)]), layout(&[Some(data)]));
        let rows = |f: &[wgpu::VertexFormat]| {
            let mut at = 0;
            let a: Vec<_> = f
                .iter()
                .enumerate()
                .map(|(i, &format)| {
                    let offset = at;
                    at += format.size();
                    wgpu::VertexAttribute { format, offset, shader_location: i as u32 }
                })
                .collect();
            (at, a)
        };
        let none = rows(&[]);
        let thing = rows(&[Float32x2, Float32x2, Float32x2, Float32x2, Uint32x4, Uint32x2]);
        let drop = rows(&[Float32x2, Uint32, Float32x2]);
        let lamp = rows(&[Float32x4, Float32x3]);
        let sum = Some(wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add } });
        // Depth: always and leave a mark, always without a mark, or only on open sky.
        let mark = Some((true, wgpu::CompareFunction::Always));
        let make = |vs: &str, fs: &str, row: &(u64, Vec<wgpu::VertexAttribute>), targets: &[(Format, Option<wgpu::BlendState>, wgpu::ColorWrites)], open: Option<(bool, wgpu::CompareFunction)>, all: bool| {
            let targets: Vec<_> = targets.iter().map(|&(format, blend, write_mask)| Some(wgpu::ColorTargetState { format, blend, write_mask })).collect();
            let buffers = [Some(wgpu::VertexBufferLayout { array_stride: row.0, step_mode: wgpu::VertexStepMode::Instance, attributes: &row.1 })];
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(if all { &both } else { &bare }),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers: if row.1.is_empty() { &[] } else { &buffers } },
                primitive: wgpu::PrimitiveState { topology: if vs == "everywhere" { wgpu::PrimitiveTopology::TriangleList } else { wgpu::PrimitiveTopology::TriangleStrip }, ..Default::default() },
                depth_stencil: open.map(|(w, c)| wgpu::DepthStencilState { format: OPEN, depth_write_enabled: Some(w), depth_compare: Some(c), stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(fs), compilation_options: Default::default(), targets: &targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        let whole = wgpu::ColorWrites::ALL;
        let px = [(PX, None, whole)];
        Pipes {
            behind: make("everywhere", "behind", &none, &px, mark, true),
            front: make("everywhere", "front", &none, &px, mark, true),
            drop: make("drop_at", "drop", &drop, &[(SOFT, sum, whole), (SOFT, sum, whole)], None, false),
            liquid: make("everywhere", "liquid", &none, &px, mark, true),
            plain: make("thing_at", "thing", &thing, &px, mark, true),
            colour: make("thing_at", "thing", &thing, &[(PX, None, wgpu::ColorWrites::RED)], Some((false, wgpu::CompareFunction::Always)), true),
            ids: make("thing_at", "thing", &thing, &[(PX, None, wgpu::ColorWrites::GREEN)], Some((true, wgpu::CompareFunction::Greater)), true),
            pool: make("pool_at", "pool", &none, &px, mark, true),
            lamp: make("lamp_at", "lamp", &lamp, &[(SOFT, sum, whole)], None, false),
            room: make("room_at", "room", &lamp, &[(SOFT, None, whole)], None, false),
            finish: make("everywhere", "finish", &none, &[(DONE, None, whole)], None, true),
            present: make("everywhere", "present", &none, &[(window, None, whole)], None, true),
        }
    }
}
