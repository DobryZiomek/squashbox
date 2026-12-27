// The same picture as gfx/view.rs paints, step by step, on a graphics card.
//
// `px` holds two numbers per pixel: a colour with its own glow in the top byte, and the id of what is
// there. The depth buffer only says whether a pixel is still open sky (0) or not (1).

struct G {
    cam: vec2i,
    size: vec2i,
    light: vec2i,
    window: vec2i,
    off: vec2f,
    inv: f32,
    time: f32,
    ambient: vec4f,
    sky: vec4f,
    ui: vec2i,
    ui_scale: i32,
    hover: u32,
    // First square of the map in the table, and how many there are.
    squares: vec4i,
    // Rows of sky, the one at the top of the view, how many layers.
    rows: vec4i,
    // Cells of the depth map, and how many rows of them lie above the view.
    deep: vec4i,
}

struct Layer {
    at: u32,
    w: i32,
    h: i32,
    y: i32,
    x: i32,
    wall: u32,
    once: u32,
    under: u32,
}

@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var<storage, read> back: array<u32>;
@group(0) @binding(2) var<storage, read> layers: array<Layer>;
@group(0) @binding(3) var<storage, read> land: array<u32>;
@group(0) @binding(4) var<storage, read> squares: array<vec4u>;
@group(0) @binding(5) var<storage, read> sprites: array<u32>;
@group(0) @binding(6) var<storage, read> ui: array<u32>;
@group(0) @binding(7) var<storage, read> depths: array<u32>;
@group(0) @binding(8) var<storage, read> pools: array<u32>;

@group(1) @binding(0) var px: texture_2d<u32>;
@group(1) @binding(1) var one: texture_2d<f32>;
@group(1) @binding(2) var two: texture_2d<f32>;

const SKY = 0u;
const WALL = 1u;
const LAND = 2u;
const AIR = 3u;
const BODY = 16u;
const INK = 0x1a1423u;

fn bayer(x: i32, y: i32) -> f32 {
    var b = array<f32, 16>(0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.);
    return (b[(y & 3) * 4 + (x & 3)] + 0.5) / 16.0;
}

fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    var h = (bitcast<u32>(x) * 0x9E3779B1u) ^ (bitcast<u32>(y) * 0x85EBCA77u) ^ (seed * 0xC2B2AE3Du);
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    h ^= h >> 12u;
    h *= 0x297A2D39u;
    h ^= h >> 15u;
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let f = floor(vec2f(x, y));
    let i = vec2i(f);
    let t = vec2f(x, y) - f;
    let s = t * t * (3.0 - 2.0 * t);
    let top = mix(hash2(i.x, i.y, seed), hash2(i.x + 1, i.y, seed), s.x);
    let bot = mix(hash2(i.x, i.y + 1, seed), hash2(i.x + 1, i.y + 1, seed), s.x);
    return mix(top, bot, s.y);
}

fn unpack(c: u32) -> vec3f {
    return vec3f(f32(c >> 16u & 255u), f32(c >> 8u & 255u), f32(c & 255u));
}

fn pack(c: vec3u) -> u32 {
    let m = min(c, vec3u(255u));
    return m.x << 16u | m.y << 8u | m.z;
}

fn tinted(c: u32, tint: u32, a: u32, glow: u32) -> u32 {
    let x = vec3u(c >> 16u & 255u, c >> 8u & 255u, c & 255u);
    let y = vec3u(tint >> 16u & 255u, tint >> 8u & 255u, tint & 255u);
    return pack((x * (256u - a) + y * a) >> vec3u(8u)) | max(c >> 24u, glow) << 24u;
}

fn modulo(a: i32, b: i32) -> i32 {
    let r = a % b;
    return select(r, r + b, r < 0);
}

// Where the square under a pixel of the world is kept: back, ground, front.
fn square(w: vec2i) -> vec4u {
    let c = (w >> vec2u(6u)) - g.squares.xy;
    if any(c < vec2i(0)) || any(c >= g.squares.zw) {
        return vec4u(0u);
    }
    return squares[c.y * g.squares.z + c.x];
}

fn pixel(at: u32, w: vec2i) -> u32 {
    if at == 0u {
        return 0u;
    }
    return land[at - 1u + u32((w.y & 63) * 64 + (w.x & 63))];
}

// `p` counts from the top left corner of the view.
fn solid(p: vec2i) -> bool {
    let w = p + g.cam;
    let at = square(w).w;
    if at == 0u {
        return false;
    }
    let x = u32(w.x & 63);
    return (land[at - 1u + u32(w.y & 63) * 2u + (x >> 5u)] >> (x & 31u) & 1u) != 0u;
}

struct Both {
    @location(0) px: vec2u,
    @builtin(frag_depth) open: f32,
}

@vertex
fn everywhere(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 1.0, 1.0);
}

fn place(p: vec2f, size: vec2i) -> vec4f {
    let q = p / vec2f(size) * 2.0 - 1.0;
    return vec4f(q.x, -q.y, 1.0, 1.0);
}

fn corner(i: u32) -> vec2f {
    return vec2f(f32(i & 1u), f32(i >> 1u));
}

// ---- backdrop, walls and ground ---------------------------------------------------------------

@fragment
fn behind(@builtin(position) at: vec4f) -> Both {
    let p = vec2i(at.xy);
    let row = clamp(p.y + g.rows.y, 0, g.rows.x - 1);
    var c = back[row * 4 + (p.x & 3)];
    var id = SKY;
    for (var k = 0; k < g.rows.z; k++) {
        let l = layers[k];
        var y = p.y + l.y;
        if l.wall != 0u {
            y = modulo(y, l.h);
        } else if y < 0 {
            continue;
        } else if y >= l.h {
            if l.under != 0u {
                c = l.under;
            }
            continue;
        }
        var x = p.x + l.x;
        if l.once != 0u {
            if x < 0 || x >= l.w {
                continue;
            }
        } else {
            x = modulo(x, l.w);
        }
        let q = back[l.at + u32(y * l.w + x)];
        if q != 0u {
            c = q;
            if l.wall != 0u && l.once == 0u {
                id = WALL;
            }
        }
    }
    let w = p + g.cam;
    let s = square(w);
    let b = pixel(s.x, w);
    if b != 0u {
        c = b;
        id = WALL;
    }
    let m = pixel(s.y, w);
    if m != 0u {
        c = m;
        id = LAND;
    }
    return Both(vec2u(c, id), select(1.0, 0.0, id == SKY));
}

@fragment
fn front(@builtin(position) at: vec4f) -> @location(0) vec2u {
    let w = vec2i(at.xy) + g.cam;
    let c = pixel(square(w).z, w);
    if c == 0u {
        discard;
    }
    return vec2u(c, AIR);
}

// ---- liquid -----------------------------------------------------------------------------------

struct Drop {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) p: vec2f,
    @location(1) @interpolate(flat) c: vec4f,
    @location(2) @interpolate(flat) look: vec4f,
}

const BLOB = 6.5;
const EDGE = 0.85;
const EDGE_BY_LAND = 0.3;

@vertex
fn drop_at(@builtin(vertex_index) i: u32, @location(0) p: vec2f, @location(1) c: u32, @location(2) look: vec2f) -> Drop {
    // Two more pixels on every side, to see where the surface is.
    let q = p + 2.0;
    var o: Drop;
    o.at = place(q + (corner(i) * 2.0 - 1.0) * 7.0, g.size + 4);
    o.p = q;
    o.c = vec4f(1.0, unpack(c) / 255.0);
    o.look = vec4f(look.x, f32(c >> 24u) / 255.0, look.y, 0.0);
    return o;
}

struct Sums {
    @location(0) one: vec4f,
    @location(1) two: vec4f,
}

@fragment
fn drop(d: Drop) -> Sums {
    let e = (d.at.xy - d.p) * (1.0 / BLOB);
    let k = 1.0 - dot(e, e);
    if k <= 0.0 {
        discard;
    }
    return Sums(d.c * (k * k), d.look * (k * k));
}

fn field(p: vec2i) -> f32 {
    return textureLoad(one, p + 2, 0).x;
}

fn wet(p: vec2i) -> bool {
    let f = field(p);
    if f >= EDGE {
        return true;
    }
    return f >= EDGE_BY_LAND && (solid(p + vec2i(0, 1)) || solid(p + vec2i(0, 2)) || solid(p + vec2i(-1, 0)) || solid(p + vec2i(1, 0)) || solid(p + vec2i(-2, 0)) || solid(p + vec2i(2, 0)));
}

fn deep_at(p: vec2i) -> f32 {
    let c = vec2i((p.x >> 3u) + 1, (p.y >> 3u) + g.deep.z);
    if c.y >= g.deep.y {
        return 0.0;
    }
    let side = clamp(select(c.x + 1, c.x - 1, (p.x & 7) < 4), 0, g.deep.x - 1);
    let a = f32(depths[c.y * g.deep.x + c.x]);
    let b = f32(depths[c.y * g.deep.x + side]);
    let t = abs(f32(p.x & 7) - 3.5) * 0.125;
    let d = select(a, a + (b - a) * t, b > 0.0);
    return max((d - 1.0) * 8.0 + f32(p.y & 7), 0.0);
}

@fragment
fn liquid(@builtin(position) at: vec4f) -> Both {
    let p = vec2i(at.xy);
    let f = field(p);
    if f < EDGE_BY_LAND {
        discard;
    }
    let under = textureLoad(px, p, 0).xy;
    if under.y == LAND || !wet(p) {
        discard;
    }
    var c = textureLoad(one, p + 2, 0).yzw * 255.0 / f;
    let look = textureLoad(two, p + 2, 0) / f;
    let clear = look.x;
    let glow = look.y;
    let gloss = look.z;
    let d = deep_at(p);
    let w = p + g.cam;
    let grain = bayer(w.x, w.y) - 0.5;
    let top = !wet(p - vec2i(0, 1)) && !solid(p - vec2i(0, 1));
    var see = clear * (1.0 - min(d * 0.004, 0.45));
    if top {
        // The surface catches the light.
        c += (255.0 - c) * (0.4 + gloss * 0.25);
        see *= 0.3;
    } else {
        // Slope of the field: lit from the upper left where it bulges.
        let gx = field(p + vec2i(1, 0)) - field(p - vec2i(1, 0));
        let gy = field(p + vec2i(0, 1)) - field(p - vec2i(0, 1));
        let bulge = clamp((gx + gy * 1.4) * gloss * 0.9, -0.25, 0.4) * clamp(1.0 - (f - EDGE) * 1.1, 0.0, 1.0);
        // Darker further down, in steps.
        let dark = floor(max(min(d * 0.0045, 0.42) * 12.0 + grain, 0.0) + 0.5) / 12.0;
        let l = p - vec2i(1, 0);
        let r = p + vec2i(1, 0);
        let b = p + vec2i(0, 1);
        let edge = (!wet(l) && !solid(l)) || (!wet(r) && !solid(r)) || (!wet(b) && !solid(b));
        c *= (1.0 - dark * (1.0 - glow)) * select(1.0, 0.8, edge);
        if bulge > 0.0 {
            c += (255.0 - c) * bulge;
        } else {
            c *= 1.0 + bulge;
        }
    }
    let m = vec3u(max(c * (1.0 - see) + unpack(under.x) * see, vec3f(0.0)));
    return Both(vec2u(pack(m) | min(u32(glow * 255.0 + 0.01), 255u) << 24u, select(under.y, WALL, under.y == SKY)), 1.0);
}

// ---- sprites, circles and dots ----------------------------------------------------------------

struct Thing {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) p: vec2f,
    @location(1) @interpolate(flat) org: vec2f,
    @location(2) @interpolate(flat) rot: vec2f,
    @location(3) @interpolate(flat) dim: vec2f,
    @location(4) @interpolate(flat) what: vec4u,
    @location(5) @interpolate(flat) wash: vec2u,
}

const SPRITE = 0u;
const DISC = 1u;

// A sprite: centre, origin, rotation, size; id, first pixel, tint; amount and glow.
// A disc: centre; radius outside and inside; how full. A box: corner and size.
@vertex
fn thing_at(@builtin(vertex_index) i: u32, @location(0) p: vec2f, @location(1) org: vec2f, @location(2) rot: vec2f, @location(3) dim: vec2f, @location(4) what: vec4u, @location(5) wash: vec2u) -> Thing {
    let k = corner(i);
    var q = p + k * dim;
    if what.x == SPRITE {
        // A little larger than it is, the pixels themselves know best.
        let l = k * (dim + 2.0) - 1.0 - org;
        q = p + vec2f(rot.x * l.x - rot.y * l.y, rot.y * l.x + rot.x * l.y);
    } else if what.x == DISC {
        q = p + (k * 2.0 - 1.0) * (org.x + 1.0);
    }
    return Thing(place(q, g.size), p, org, rot, dim, what, wash);
}

@fragment
fn thing(t: Thing) -> @location(0) vec2u {
    let e = t.at.xy - t.p;
    if t.what.x == SPRITE {
        let q = vec2f(t.rot.x * e.x + t.rot.y * e.y, t.rot.x * e.y - t.rot.y * e.x) + t.org;
        let i = vec2i(floor(q));
        let dim = vec2i(t.dim);
        if any(i < vec2i(0)) || any(i >= dim) {
            discard;
        }
        let c = sprites[t.what.z + u32(i.y * dim.x + i.x)];
        if c == 0u {
            discard;
        }
        if t.wash.x == 0u && t.wash.y == 0u {
            return vec2u(c, t.what.y);
        }
        return vec2u(tinted(c, t.what.w, t.wash.x, t.wash.y), t.what.y);
    }
    if t.what.x == DISC {
        let d = dot(e, e);
        let i = vec2i(t.at.xy);
        if d > t.org.x * t.org.x || d < t.org.y * t.org.y || bayer(i.x, i.y) >= t.rot.x {
            discard;
        }
    }
    return vec2u(t.what.w, t.what.y);
}

// ---- pools that belong to a place -------------------------------------------------------------

struct Pool {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) k: u32,
}

fn num(i: u32) -> f32 {
    return bitcast<f32>(pools[i]);
}

@vertex
fn pool_at(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> Pool {
    let k = n * 16u;
    let lo = vec2f(floor(num(k)), num(k + 2u) - 70.0);
    let hi = vec2f(ceil(num(k + 1u)), num(k + 3u));
    return Pool(place(mix(lo, hi, corner(i)), g.size), k);
}

// Is this inside of a hull that floats? There is no water in there.
fn dry(k: u32, x: i32, q: vec2f) -> bool {
    let first = pools[k + 10u];
    for (var n = 0u; n < pools[k + 11u]; n++) {
        let d = first + n * 10u;
        let p = vec2f(num(d), num(d + 1u));
        if abs(p.x - f32(g.cam.x) - f32(x)) >= num(d + 9u) {
            continue;
        }
        let e = q - p;
        let r = vec2f(num(d + 2u), num(d + 3u));
        let l = vec2f(r.x * e.x + r.y * e.y, r.x * e.y - r.y * e.x) + vec2f(num(d + 4u), num(d + 5u));
        let row = i32(floor(l.y)) - bitcast<i32>(pools[d + 6u]);
        if row >= 0 && row < i32(pools[d + 7u]) {
            let at = pools[d + 8u] + u32(row) * 2u;
            if l.x >= f32(bitcast<i32>(pools[at])) && l.x < f32(bitcast<i32>(pools[at + 1u])) {
                return true;
            }
        }
    }
    return false;
}

@fragment
fn pool(o: Pool) -> Both {
    let k = o.k;
    let p = vec2i(o.at.xy);
    let x = f32(p.x);
    let u = max(x - num(k), 0.0) * 0.25;
    let i = min(u32(u), pools[k + 9u] - 2u);
    let at = pools[k + 8u] + i;
    let wave = num(at) + (num(at + 1u) - num(at)) * (u - f32(i));
    let wx = x + f32(g.cam.x);
    let idle = sin(wx * 0.052 + g.time * 1.3) * 0.8 + sin(wx * 0.021 - g.time * 0.8);
    let s = i32(floor(num(k + 2u) + wave + idle + 0.5));
    if p.y < s || p.y >= i32(num(k + 3u)) {
        discard;
    }
    let under = textureLoad(px, p, 0).xy;
    if under.y == LAND || dry(k, p.x, vec2f(p + g.cam) + 0.5) {
        discard;
    }
    let d = p.y - s;
    if pools[k + 7u] != 0u {
        // Slow plates of crust with fire in between.
        let fx = wx + g.time * 5.0;
        let fy = f32(p.y + g.cam.y);
        let n = noise2(fx * 0.035, fy * 0.06 + g.time * 0.05, 311u) * 0.7 + noise2(fx * 0.11 - g.time * 0.2, fy * 0.15, 313u) * 0.3;
        let heat = 1.0 - min(abs(n - 0.5) * 5.0, 1.0) + select(0.0, 0.35, d < 3) + (bayer(p.x + g.cam.x, p.y + g.cam.y) - 0.5) * 0.12;
        var c = 0x6e6a2018u;
        if heat > 0.9 {
            c = 0xffffe07au;
        } else if heat > 0.66 {
            c = 0xfaffa032u;
        } else if heat > 0.4 {
            c = 0xdcf0641eu;
        } else if heat > 0.16 {
            c = 0xaab43418u;
        }
        return Both(vec2u(c, select(WALL, AIR, d == 0)), 1.0);
    }
    if d == 0 {
        return Both(vec2u(pools[k + 12u], AIR), 1.0);
    }
    let a = select(min(104 + d / 3, 196), 86, d < 3);
    let b = max(255 - i32(f32(255 - a) * num(k + 5u)), 40);
    return Both(vec2u(tinted(under.x, pools[k + 4u], u32(b), pools[k + 6u]), select(under.y, WALL, under.y == SKY)), 1.0);
}

// ---- light ------------------------------------------------------------------------------------

struct Lamp {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) p: vec4f,
    @location(1) @interpolate(flat) c: vec3f,
}

@vertex
fn lamp_at(@builtin(vertex_index) i: u32, @location(0) p: vec4f, @location(1) c: vec3f) -> Lamp {
    return Lamp(place(p.xy + (corner(i) * 2.0 - 1.0) * (p.z + 1.0), g.light), p, c);
}

@fragment
fn lamp(l: Lamp) -> @location(0) vec4f {
    let e = l.at.xy - l.p.xy;
    let f = max(1.0 - dot(e, e) / (l.p.z * l.p.z), 0.0);
    return vec4f(l.c * (f * f), 0.0);
}

// A room has a light of its own: `p` is its corners.
@vertex
fn room_at(@builtin(vertex_index) i: u32, @location(0) p: vec4f, @location(1) c: vec3f) -> Lamp {
    return Lamp(place(mix(p.xy, p.zw, corner(i)), g.light), p, c);
}

@fragment
fn room(l: Lamp) -> @location(0) vec4f {
    return vec4f(l.c, 0.0);
}

fn lit_at(p: vec2i) -> vec3f {
    let fy = (f32(p.y) + 0.5) * 0.25 - 0.5;
    let iy = max(floor(fy), 0.0);
    let ty = clamp(fy - iy, 0.0, 1.0);
    // Pixels 0 and 1 sit left of the first cell's centre.
    let ix = (p.x + 2) / 4 - 1;
    let tx = select((f32((p.x + 2) & 3) + 0.5) * 0.25, 0.0, ix < 0);
    let a = vec2i(max(ix, 0), i32(iy));
    let up = mix(textureLoad(one, a, 0).xyz, textureLoad(one, a + vec2i(1, 0), 0).xyz, tx);
    let down = mix(textureLoad(one, a + vec2i(0, 1), 0).xyz, textureLoad(one, a + vec2i(1, 1), 0).xyz, tx);
    return mix(up, down, ty);
}

fn shade(c: u32, l: vec3f, add: vec3f) -> vec4f {
    return vec4f(min(floor(max(unpack(c) * l + add * 255.0, vec3f(0.0))), vec3f(255.0)) / 255.0, 1.0);
}

fn id_at(p: vec2i) -> u32 {
    return textureLoad(px, clamp(p, vec2i(0), g.size - 1), 0).y;
}

@fragment
fn finish(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let me = textureLoad(px, p, 0).xy;
    let c = me.x;
    let i = me.y;
    let up = id_at(p - vec2i(0, 1));
    let down = id_at(p + vec2i(0, 1));
    let left = id_at(p - vec2i(1, 0));
    let right = id_at(p + vec2i(1, 0));
    let l = lit_at(p);
    // Light comes in steps with a dither between them.
    let b = bayer(p.x + g.cam.x, p.y + g.cam.y);
    let d = (b - 0.5) * (1.0 / 9.0);
    if i < BODY {
        if (up >= BODY || down >= BODY || left >= BODY || right >= BODY) && i != AIR && (c >> 24u) < 64u {
            if g.hover != 0u && ((up >> 4u) == g.hover || (down >> 4u) == g.hover || (left >> 4u) == g.hover || (right >> 4u) == g.hover) {
                return vec4f(255.0, 233.0, 176.0, 255.0) / 255.0;
            }
            // One dark pixel around everything that moves.
            return shade(INK, vec3f(0.55 + d), vec3f(0.0));
        }
        if i == SKY {
            // Air doesn't darken, but lamps leave a haze in it.
            let more = max(l - g.ambient.xyz, vec3f(0.0));
            let k = 0.2 * 36.0 / (max(more.x, max(more.y, more.z)) + 1.1);
            return shade(c, g.sky.xyz, floor(more * k + b) * (1.0 / 36.0));
        }
    }
    var k = 1.0;
    var add = 0.0;
    if i >= BODY {
        let mine = i >> 4u;
        if up != i {
            if (up >> 4u) != mine {
                add = 0.13; // rim light from above
            } else if up > i {
                k = 0.72;
            }
        } else if down != i && (down >> 4u) != mine {
            k = 0.72;
        }
        if left != i && left >= BODY && left > i {
            k *= select(0.5, 0.74, (left >> 4u) == mine);
        } else if right != i && right >= BODY && right > i {
            k *= select(0.5, 0.74, (right >> 4u) == mine);
        }
    }
    let em = f32(c >> 24u) * (1.0 / 255.0);
    // Brightness moves in steps, but all three channels together, so the hue stays put.
    let top = max(max(l.x, max(l.y, l.z)), 0.02);
    let step = trunc(min(top + d, 1.6) * 9.0 + 0.5) * (1.0 / 9.0);
    let q = l * (step / top * k + add) * (1.0 - em) + em;
    return shade(c, q, max(l - g.ambient.xyz, vec3f(0.0)) * 0.05);
}

// ---- into the window --------------------------------------------------------------------------

@fragment
fn present(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let w = clamp(vec2i((at.xy + g.off) * g.inv), vec2i(0), g.size - 1);
    var c = vec3u(textureLoad(one, w, 0).xyz * 255.0 + 0.5);
    let u = p / g.ui_scale;
    if u.x < g.ui.x && u.y < g.ui.y {
        let o = ui[u.y * g.ui.x + u.x];
        let a = o >> 24u;
        c = (vec3u(o >> 16u & 255u, o >> 8u & 255u, o & 255u) * a + c * (255u - a)) / 255u;
    }
    return vec4f(vec3f(c) / 255.0, 1.0);
}