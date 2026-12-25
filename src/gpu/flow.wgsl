// The hard part of phys/fluid.rs, function by function: drift, crowd, shove, collide, blend.

struct G {
    gravity: vec2f,
    h: f32,
    tick: u32,
    cols: i32,
    top: i32,
    end: i32,
    run: u32,
    yards: vec2i,
    // Which substep this is, and how much room there is for rubs and knocks.
    s: u32,
    rubs: u32,
    knocks: u32,
    rows: i32,
    spare: vec2u,
}

struct Grain {
    p: vec2f,
    v: vec2f,
    hold: u32,
    met: u32,
    c: u32,
    heat: f32,
    k: u32,
    age: f32,
    rho: f32,
    near: f32,
}

struct Flow {
    mass: f32,
    thick: f32,
    stiff: f32,
    stiffen: f32,
    grip: f32,
    cling: f32,
    pull: f32,
    blend: f32,
    sticky: u32,
    a: u32,
    b: u32,
    c: u32,
}

struct Stone {
    v: array<vec2f, 8>,
    nrm: array<vec2f, 8>,
    lo: vec2f,
    hi: vec2f,
    radius: f32,
    belt: f32,
    n: u32,
    body: u32,
    slot: u32,
    flags: u32,
    spare: vec2u,
}

struct Stand {
    p: vec2f,
    q: vec2f,
    v: vec2f,
    w: f32,
    spare: f32,
}

struct Rub {
    slot: u32,
    n: u32,
    j: vec2f,
    turn: f32,
    aside: f32,
    k: array<f32, 6>,
    flow: vec2f,
    spare: vec2u,
}

struct Knock {
    bead: u32,
    body: u32,
    v: f32,
    spare: u32,
}

struct Rubs {
    n: atomic<u32>,
    a: u32,
    b: u32,
    c: u32,
    all: array<Rub>,
}

struct Knocks {
    n: atomic<u32>,
    a: u32,
    b: u32,
    c: u32,
    all: array<Knock>,
}

@group(0) @binding(0) var<uniform> g: G;
@group(0) @binding(1) var<storage, read> first: array<vec2f>;
@group(0) @binding(2) var<storage, read> start: array<u32>;
@group(0) @binding(3) var<storage, read> run: array<u32>;
@group(0) @binding(4) var<storage, read_write> now: array<Grain>;
// Where it is about to go, and how crowded it is there.
@group(0) @binding(5) var<storage, read_write> to: array<vec4f>;
@group(0) @binding(6) var<storage, read_write> next: array<Grain>;
@group(0) @binding(7) var<storage, read> stones: array<Stone>;
@group(0) @binding(8) var<storage, read> stands: array<Stand>;
@group(0) @binding(9) var<storage, read> yards: array<u32>;
@group(0) @binding(10) var<storage, read> flows: array<Flow>;
@group(0) @binding(11) var<storage, read_write> rubs: Rubs;
@group(0) @binding(12) var<storage, read_write> knocks: Knocks;

const REACH = 9.0;
const GAP = 4.4;
const RAD = 2.0;
const WEIGHT = 0.6;
const HARD = 150.0;
const CLOSE = 0.8;
const CELL = 11.5;
const YARD = 32.0;
const SUB = 3u;
const REST = 1.48;
const PUSH = 1.5;
const CROWD = 0.3;
const LIFT = 1.3;
const WADE = 0.85;
const SLOW = 20.0;
const FAST = 1300.0;
const CHAIN = 60u;
const FELT = 2.8;
const NONE = 0xffffffffu;
const MOVES = 1u;
const STATIC = 2u;
const WADES = 4u;

fn hash2(x: u32, y: u32, seed: u32) -> f32 {
    var h = (x * 0x9E3779B1u) ^ (y * 0x85EBCA77u) ^ (seed * 0xC2B2AE3Du);
    h ^= h >> 15u;
    h *= 0x2C1B3C6Du;
    h ^= h >> 12u;
    h *= 0x297A2D39u;
    h ^= h >> 15u;
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn perp(v: vec2f) -> vec2f {
    return vec2f(-v.y, v.x);
}

fn cross2(a: vec2f, b: vec2f) -> f32 {
    return a.x * b.y - a.y * b.x;
}

fn clamp_len(v: vec2f, m: f32) -> vec2f {
    let l = length(v);
    return select(v, v * (m / l), l > m);
}

// Beads that may be neighbours lie in three rows of three cells. The list is the one from the start
// of the tick, for all of it.
fn row_of(p: vec2f, y: i32) -> vec2u {
    let cy = i32(p.y / CELL) + y;
    if cy < g.top || cy >= g.end {
        return vec2u(0u);
    }
    let x = clamp(i32(p.x / CELL), 0, g.cols - 1);
    let r = cy * g.cols;
    return vec2u(start[r + max(x - 1, 0)], start[r + min(x + 1, g.cols - 1) + 1]);
}

fn listed(p: vec2f, j: u32) -> bool {
    let e = first[j] - p;
    return dot(e, e) < CELL * CELL;
}

@compute @workgroup_size(64)
fn drift(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= g.run {
        return;
    }
    let i = run[id.x];
    let me = now[i];
    let f = flows[me.k];
    let home = first[i];
    var dv = vec2f(0.0);
    var sum = 0.0;
    var all = 0.0;
    for (var y = -1; y <= 1; y++) {
        let r = row_of(home, y);
        for (var j = r.x; j < r.y; j++) {
            if j == i || !listed(home, j) {
                continue;
            }
            let e = now[j].p - me.p;
            let d2 = dot(e, e);
            if d2 < REACH * REACH {
                let q = 1.0 - sqrt(d2) * (1.0 / REACH);
                let m = q * flows[now[j].k].mass;
                dv += (now[j].v - me.v) * m;
                sum += m;
                all += q;
            }
        }
    }
    let pull = g.gravity * g.h;
    var v = me.v + pull;
    if sum > 0.0 {
        dv /= sum;
        let thick = min(f.thick + length(dv) * 0.003, max(f.thick, 0.6));
        v += dv * thick + pull * clamp(1.0 - sum / (all * f.mass), -2.0, 0.7);
    }
    to[i] = vec4f(me.p + clamp_len(v, FAST) * g.h, 0.0, 0.0);
}

@compute @workgroup_size(64)
fn crowd(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= g.run {
        return;
    }
    let i = run[id.x];
    let p = to[i].xy;
    let home = first[i];
    var a = 0.0;
    var b = 0.0;
    for (var y = -1; y <= 1; y++) {
        let r = row_of(home, y);
        for (var j = r.x; j < r.y; j++) {
            if j == i || !listed(home, j) {
                continue;
            }
            let e = to[j].xy - p;
            let d2 = dot(e, e);
            if d2 < REACH * REACH {
                let q = 1.0 - sqrt(d2) * (1.0 / REACH);
                a += q * q;
                b += q * q * q;
            }
        }
    }
    to[i].z = a;
    to[i].w = b;
}

// Signed distance from a local point to the outline, and the way out.
fn gap_of(s: u32, p: vec2f) -> vec3f {
    let n = stones[s].n;
    let radius = stones[s].radius;
    if n == 1u {
        let e = p - stones[s].v[0];
        let l = length(e);
        if l > 1e-9 {
            return vec3f(l - radius, e / l);
        }
        return vec3f(-radius, 0.0, -1.0);
    }
    var best = -1e30;
    var at = 0u;
    for (var i = 0u; i < n; i++) {
        let d = dot(stones[s].nrm[i], p - stones[s].v[i]);
        if d > best {
            best = d;
            at = i;
        }
    }
    if best > 0.0 {
        let a = stones[s].v[at];
        let b = stones[s].v[select(at + 1u, 0u, at + 1u == n)];
        let e = b - a;
        let t = dot(p - a, e);
        if t < 0.0 || t > dot(e, e) {
            let d = p - select(b, a, t < 0.0);
            let l = length(d);
            return vec3f(l - radius, select(vec2f(0.0), d / l, l > 1e-9));
        }
    }
    return vec3f(best - radius, stones[s].nrm[at]);
}

// Where a line gets into it: how far along, and the side. Less than 0 if it doesn't.
fn ray_of(s: u32, o: vec2f, d: vec2f) -> vec3f {
    let miss = vec3f(-1.0, 0.0, 0.0);
    let n = stones[s].n;
    let radius = stones[s].radius;
    let l = length(d);
    let back = vec3f(0.0, select(vec2f(0.0), -d / l, l > 1e-9));
    if n == 1u {
        let e = o - stones[s].v[0];
        let b = dot(e, d);
        let c = dot(e, e) - radius * radius;
        if c <= 0.0 {
            return back;
        }
        let a = dot(d, d);
        let disc = b * b - a * c;
        if disc < 0.0 || a < 1e-12 {
            return miss;
        }
        let t = (-b - sqrt(disc)) / a;
        if t < 0.0 || t > 1.0 {
            return miss;
        }
        return vec3f(t, normalize(e + d * t));
    }
    var lo = 0.0;
    var hi = 1.0;
    var at = NONE;
    for (var i = 0u; i < n; i++) {
        let num = dot(stones[s].nrm[i], stones[s].v[i] - o) + radius;
        let den = dot(stones[s].nrm[i], d);
        if den == 0.0 {
            if num < 0.0 {
                return miss;
            }
        } else if den < 0.0 && num < lo * den {
            lo = num / den;
            at = i;
        } else if den > 0.0 && num < hi * den {
            hi = num / den;
        }
        if hi < lo {
            return miss;
        }
    }
    if at == NONE {
        return back;
    }
    return vec3f(lo, stones[s].nrm[at]);
}

fn knock(bead: u32, body: u32, v: f32) {
    let n = atomicAdd(&knocks.n, 1u);
    if n < g.knocks {
        knocks.all[n] = Knock(bead, body, v, 0u);
    }
}

fn rub(r: Rub) {
    let n = atomicAdd(&rubs.n, 1u);
    if n < g.rubs {
        rubs.all[n] = r;
    }
}

struct Hit {
    q: vec2f,
    at: vec2f,
    u: vec2f,
    on: bool,
    met: u32,
}

// Keep one bead out of everything solid.
fn collide(i: u32, f: Flow, start_at: vec2f, start_q: vec2f, last: bool) -> Hit {
    var q = start_q;
    var at = start_at;
    var u_on = vec2f(0.0);
    var on = false;
    var met = NONE;
    let h = g.h;
    let mine = now[i].met;
    let vel = now[i].v;
    // Where being crowded and its own weight take it.
    let crowd = q - to[i].xy + g.gravity * (h * h);
    let way = q - at;
    let fast = dot(way, way) > 4.0;
    var lo = q - FELT;
    var hi = q + FELT;
    if fast {
        lo = min(lo, at - 0.1);
        hi = max(hi, at + 0.1);
    }
    let y = clamp(vec2i(at / YARD), vec2i(0), g.yards - 1);
    let c = u32(y.y * g.yards.x + y.x);
    let base = u32(g.yards.x * g.yards.y) + 1u;
    for (var e = yards[c]; e < yards[c + 1u]; e++) {
        let s = yards[base + e];
        let blo = stones[s].lo;
        let bhi = stones[s].hi;
        if any(blo > hi) || any(lo > bhi) {
            continue;
        }
        if !fast && (any(q < blo - FELT) || any(q > bhi + FELT)) {
            continue;
        }
        let flags = stones[s].flags;
        let body = stones[s].body;
        let slot = stones[s].slot;
        let o = stands[slot * SUB + g.s];
        let d = q - o.p;
        let l = vec2f(o.q.x * d.x + o.q.y * d.y, o.q.x * d.y - o.q.y * d.x);
        let da = at - o.p;
        let a = vec2f(o.q.x * da.x + o.q.y * da.y, o.q.x * da.y - o.q.y * da.x);
        let near = gap_of(s, l);
        var gap = near.x;
        var n = near.yz;
        if gap >= FELT || (fast && gap > 0.0) {
            var through = false;
            if fast {
                let r = ray_of(s, a, l - a);
                if r.x >= 0.0 && dot(l - a, r.yz) < 0.0 {
                    // Right through and out on the other side.
                    through = true;
                    n = r.yz;
                    gap = dot((l - a) * (1.0 - r.x), n);
                }
            }
            if !through && gap >= FELT {
                continue;
            }
        } else if gap < 0.0 && stones[s].n > 2u {
            // It got inside. Send it back out where it came in.
            if gap_of(s, a).x > 0.0 {
                let r = ray_of(s, a, l - a);
                if r.x >= 0.0 {
                    let m = r.yz;
                    var best = -1e30;
                    for (var k = 0u; k < stones[s].n; k++) {
                        if dot(stones[s].nrm[k], m) > 0.999 {
                            best = max(best, dot(m, l - stones[s].v[k]));
                        }
                    }
                    gap = max(best, -14.0);
                    n = m;
                }
            }
        }
        n = vec2f(o.q.x * n.x - o.q.y * n.y, o.q.y * n.x + o.q.x * n.y);
        let m = f.mass * WEIGHT * LIFT;
        let moves = (flags & MOVES) != 0u;
        let counts = (flags & STATIC) == 0u || f.sticky != 0u;
        if gap > RAD {
            let pulled = min(gap - RAD, f.cling);
            q -= n * pulled;
            if pulled > 0.0 && moves {
                // It pulls at the body just as much.
                let j = n * (pulled * m / h);
                rub(Rub(slot, 0u, j, cross2(q - o.p, j), 0.0, array<f32, 6>(), vec2f(0.0), vec2u(0u)));
            }
            if last && gap < RAD + CLOSE && counts {
                knock(i, body, 0.0);
            }
            continue;
        }
        let u = o.v + perp(q - o.p) * o.w + perp(n) * stones[s].belt;
        let push = RAD - gap;
        let closing = clamp(dot(u * h - (q - at), n), 0.0, push);
        q += n * push;
        at += n * (push - closing);
        var slip = q - at - u * h;
        slip -= n * dot(slip, n);
        q -= slip * f.grip;
        u_on = u;
        on = true;
        if (last && counts) || closing > HARD * h {
            knock(i, body, closing / h);
        }
        if !moves {
            continue;
        }
        // Around a leg that walks, most of it flows past.
        var mm = m;
        var drag = m * f.grip;
        if (flags & WADES) != 0u {
            mm = m * (1.0 - WADE * n.x * n.x);
            drag = m * f.grip * (1.0 - WADE * n.y * n.y);
        }
        let j = (slip * drag - n * (closing * mm)) / h;
        let arm = q - n * RAD - o.p;
        let slow = clamp(SLOW * h - dot(crowd, n), 0.0, closing);
        // Beads that move along already aren't in the way a second time.
        let again = mine == body;
        var k = array<f32, 6>();
        if closing > 0.0 && !again {
            let t = cross2(arm, n);
            k[0] += n.x * n.x * mm;
            k[1] += n.x * n.y * mm;
            k[2] += n.y * n.y * mm;
            k[3] += n.x * t * mm;
            k[4] += n.y * t * mm;
            k[5] += t * t * mm;
        }
        let w = drag * select(1.0, 1.0 - f.grip, again);
        let p = perp(n);
        let t = cross2(arm, p);
        k[0] += p.x * p.x * w;
        k[1] += p.x * p.y * w;
        k[2] += p.y * p.y * w;
        k[3] += p.x * t * w;
        k[4] += p.y * t * w;
        k[5] += t * t * w;
        rub(Rub(slot, 1u, j, cross2(arm, j), -n.x * slow * (mm / h), k, vel, vec2u(0u)));
        met = body;
    }
    return Hit(q, at, u_on, on, met);
}

fn pressure(r: f32, pull: f32) -> f32 {
    return max(PUSH * (r - REST), -pull);
}

@compute @workgroup_size(64)
fn shove(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= g.run {
        return;
    }
    let i = run[id.x];
    let me = now[i];
    let f = flows[me.k];
    let stiff = select(f.stiff, f.stiff + f.stiffen * me.age, f.stiffen > 0.0);
    let home = first[i];
    let t = to[i];
    let mine = pressure(t.z, f.pull);
    let close = CROWD * t.w;
    var d = vec2f(0.0);
    var hold = CHAIN;
    var flow = vec2f(0.0);
    var sum = 0.0;
    for (var y = -1; y <= 1; y++) {
        let r = row_of(home, y);
        for (var j = r.x; j < r.y; j++) {
            if j == i || !listed(home, j) {
                continue;
            }
            let o = to[j];
            let e = t.xy - o.xy;
            let d2 = dot(e, e);
            if d2 >= REACH * REACH {
                continue;
            }
            let fo = flows[now[j].k];
            let l = sqrt(d2);
            let q = 1.0 - l * (1.0 / REACH);
            var dir = vec2f(0.0);
            if l > 1e-3 {
                dir = e / l;
            } else {
                let a = hash2(i, j, 7u) * 6.283;
                dir = vec2f(cos(a), sin(a));
            }
            let push = (mine + pressure(o.z, fo.pull)) * 0.5 * q + (close + CROWD * o.w) * 0.5 * q * q;
            // Whatever is lighter moves more, so oil ends up on top.
            d += dir * (push * 2.0 * fo.mass / (f.mass + fo.mass));
            let held = now[j].hold;
            if stiff > 0.0 && held < CHAIN && fo.stiff > 0.0 {
                hold = min(hold, held);
                if held <= me.hold {
                    flow += now[j].v * q;
                    sum += q;
                }
            }
        }
    }
    let c = collide(i, f, me.p, t.xy + clamp_len(d, 1.2), g.s + 1u == SUB);
    var q = c.q;
    hold = min(hold + 1u, 255u);
    if c.on {
        hold = 1u;
        flow = c.u;
        sum = 1.0;
    }
    if stiff > 0.0 && hold < CHAIN && sum > 0.0 {
        // Held up by something: stays put unless pushed hard enough.
        let go = flow * (g.h / sum);
        let e = q - c.at - go;
        if dot(e, e) < stiff * stiff {
            q = c.at + go;
        }
    }
    next[i].p = q;
    next[i].v = clamp_len((q - c.at) / g.h, FAST);
    next[i].hold = hold;
    next[i].met = c.met;
}

@compute @workgroup_size(64)
fn settle(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= g.run {
        return;
    }
    let i = run[id.x];
    now[i].p = next[i].p;
    now[i].v = next[i].v;
    now[i].hold = next[i].hold;
    now[i].met = next[i].met;
    now[i].rho = to[i].z;
    now[i].near = to[i].w;
}

// Colours run into each other, and warmth evens out within a liquid.
@compute @workgroup_size(64)
fn blend(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= g.run {
        return;
    }
    let i = run[id.x];
    let me = now[i];
    let f = flows[me.k];
    let home = first[i];
    var c = vec3f(0.0);
    var sum = 0.0;
    var heat = 0.0;
    var same = 0.0;
    for (var y = -1; y <= 1; y++) {
        let r = row_of(home, y);
        for (var j = r.x; j < r.y; j++) {
            let e = first[j] - home;
            if j == i || dot(e, e) > REACH * REACH {
                continue;
            }
            let k = flows[now[j].k].blend;
            if k > 0.0 {
                let o = now[j].c;
                c += vec3f(f32(o >> 16u & 255u), f32(o >> 8u & 255u), f32(o & 255u)) * k;
                sum += k;
            }
            if now[j].k == me.k {
                heat += now[j].heat;
                same += 1.0;
            }
        }
    }
    next[i].c = me.c;
    next[i].heat = me.heat;
    if sum > 0.0 && f.blend > 0.0 {
        let was = vec3f(f32(me.c >> 16u & 255u), f32(me.c >> 8u & 255u), f32(me.c & 255u));
        // Rounded up or down at random, or slow changes would never happen.
        let dice = vec3f(hash2(i, g.tick * 3u + 16u, 5u), hash2(i, g.tick * 3u + 8u, 5u), hash2(i, g.tick * 3u, 5u));
        let n = min(vec3u(max(was + (c / sum - was) * f.blend + dice, vec3f(0.0))), vec3u(255u));
        next[i].c = n.x << 16u | n.y << 8u | n.z;
    }
    if same > 0.0 {
        next[i].heat = me.heat + (heat / same - me.heat) * 0.06;
    }
}

@compute @workgroup_size(64)
fn blended(@builtin(global_invocation_id) id: vec3u) {
    if id.x < g.run {
        let i = run[id.x];
        now[i].c = next[i].c;
        now[i].heat = next[i].heat;
    }
}
