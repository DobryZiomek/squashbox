//! Lane-parallel arithmetic on whatever the CPU offers: AVX2, SSE2, or plain arrays.
//!
//! The contact solver is written once against [`Wide`] and compiled for each instruction set.
//! The best one is picked at run time, so a single binary is fast everywhere.
#![allow(clippy::missing_safety_doc)]

use super::solver::SBody;

/// A small bundle of `f32` lanes. All methods are `unsafe` because the caller must be running
/// on a CPU that supports the instruction set behind the implementation.
pub trait Wide: Copy {
    const N: usize;
    unsafe fn splat(x: f32) -> Self;
    unsafe fn load(p: *const f32) -> Self;
    unsafe fn store(self, p: *mut f32);
    unsafe fn add(self, o: Self) -> Self;
    unsafe fn sub(self, o: Self) -> Self;
    unsafe fn mul(self, o: Self) -> Self;
    /// `self * b + c`
    unsafe fn fma(self, b: Self, c: Self) -> Self;
    /// `c - self * b`
    unsafe fn fnma(self, b: Self, c: Self) -> Self;
    unsafe fn min(self, o: Self) -> Self;
    unsafe fn max(self, o: Self) -> Self;
    /// Per lane: `if self > 0 { a } else { b }`
    unsafe fn pos(self, a: Self, b: Self) -> Self;
    /// Read one body per lane and turn rows into columns: vx, vy, w, _, dx, dy, c, s.
    unsafe fn gather(bodies: *const SBody, idx: *const u32) -> [Self; 8];
    /// Write velocities back, one body per lane.
    unsafe fn scatter(bodies: *mut SBody, idx: *const u32, vx: Self, vy: Self, w: Self);
}

/// Portable fallback. Compilers turn these loops into vector code where they can.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Arr(pub [f32; 4]);

macro_rules! lanes {
    ($i:ident => $e:expr) => {{
        let mut r = [0.0f32; 4];
        for $i in 0..4 {
            r[$i] = $e;
        }
        Arr(r)
    }};
}

impl Wide for Arr {
    const N: usize = 4;
    #[inline(always)]
    unsafe fn splat(x: f32) -> Self {
        Arr([x; 4])
    }
    #[inline(always)]
    unsafe fn load(p: *const f32) -> Self {
        lanes!(i => *p.add(i))
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut f32) {
        for i in 0..4 {
            *p.add(i) = self.0[i];
        }
    }
    #[inline(always)]
    unsafe fn add(self, o: Self) -> Self {
        lanes!(i => self.0[i] + o.0[i])
    }
    #[inline(always)]
    unsafe fn sub(self, o: Self) -> Self {
        lanes!(i => self.0[i] - o.0[i])
    }
    #[inline(always)]
    unsafe fn mul(self, o: Self) -> Self {
        lanes!(i => self.0[i] * o.0[i])
    }
    #[inline(always)]
    unsafe fn fma(self, b: Self, c: Self) -> Self {
        lanes!(i => self.0[i] * b.0[i] + c.0[i])
    }
    #[inline(always)]
    unsafe fn fnma(self, b: Self, c: Self) -> Self {
        lanes!(i => c.0[i] - self.0[i] * b.0[i])
    }
    #[inline(always)]
    unsafe fn min(self, o: Self) -> Self {
        lanes!(i => if self.0[i] < o.0[i] { self.0[i] } else { o.0[i] })
    }
    #[inline(always)]
    unsafe fn max(self, o: Self) -> Self {
        lanes!(i => if self.0[i] > o.0[i] { self.0[i] } else { o.0[i] })
    }
    #[inline(always)]
    unsafe fn pos(self, a: Self, b: Self) -> Self {
        lanes!(i => if self.0[i] > 0.0 { a.0[i] } else { b.0[i] })
    }
    #[inline(always)]
    unsafe fn gather(bodies: *const SBody, idx: *const u32) -> [Self; 8] {
        let mut r = [Arr([0.0; 4]); 8];
        for l in 0..4 {
            let row = bodies.add(*idx.add(l) as usize) as *const f32;
            for (k, col) in r.iter_mut().enumerate() {
                col.0[l] = *row.add(k);
            }
        }
        r
    }
    #[inline(always)]
    unsafe fn scatter(bodies: *mut SBody, idx: *const u32, vx: Self, vy: Self, w: Self) {
        for l in 0..4 {
            let row = bodies.add(*idx.add(l) as usize) as *mut f32;
            *row = vx.0[l];
            *row.add(1) = vy.0[l];
            *row.add(2) = w.0[l];
        }
    }
}

#[cfg(target_arch = "x86_64")]
pub mod x86 {
    use super::*;
    use std::arch::x86_64::*;

    /// Four lanes. Every 64-bit x86 CPU has this.
    #[derive(Clone, Copy)]
    pub struct Sse(__m128);

    impl Wide for Sse {
        const N: usize = 4;
        #[inline(always)]
        unsafe fn splat(x: f32) -> Self {
            Sse(_mm_set1_ps(x))
        }
        #[inline(always)]
        unsafe fn load(p: *const f32) -> Self {
            Sse(_mm_loadu_ps(p))
        }
        #[inline(always)]
        unsafe fn store(self, p: *mut f32) {
            _mm_storeu_ps(p, self.0)
        }
        #[inline(always)]
        unsafe fn add(self, o: Self) -> Self {
            Sse(_mm_add_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn sub(self, o: Self) -> Self {
            Sse(_mm_sub_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn mul(self, o: Self) -> Self {
            Sse(_mm_mul_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn fma(self, b: Self, c: Self) -> Self {
            Sse(_mm_add_ps(_mm_mul_ps(self.0, b.0), c.0))
        }
        #[inline(always)]
        unsafe fn fnma(self, b: Self, c: Self) -> Self {
            Sse(_mm_sub_ps(c.0, _mm_mul_ps(self.0, b.0)))
        }
        #[inline(always)]
        unsafe fn min(self, o: Self) -> Self {
            Sse(_mm_min_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn max(self, o: Self) -> Self {
            Sse(_mm_max_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn pos(self, a: Self, b: Self) -> Self {
            let m = _mm_cmpgt_ps(self.0, _mm_setzero_ps());
            Sse(_mm_or_ps(_mm_and_ps(m, a.0), _mm_andnot_ps(m, b.0)))
        }
        #[inline(always)]
        unsafe fn gather(b: *const SBody, idx: *const u32) -> [Self; 8] {
            macro_rules! quad {
                ($off:expr) => {{
                    let r0 = _mm_load_ps((b.add(*idx as usize) as *const f32).add($off));
                    let r1 = _mm_load_ps((b.add(*idx.add(1) as usize) as *const f32).add($off));
                    let r2 = _mm_load_ps((b.add(*idx.add(2) as usize) as *const f32).add($off));
                    let r3 = _mm_load_ps((b.add(*idx.add(3) as usize) as *const f32).add($off));
                    let (t0, t1) = (_mm_unpacklo_ps(r0, r1), _mm_unpackhi_ps(r0, r1));
                    let (t2, t3) = (_mm_unpacklo_ps(r2, r3), _mm_unpackhi_ps(r2, r3));
                    [_mm_movelh_ps(t0, t2), _mm_movehl_ps(t2, t0), _mm_movelh_ps(t1, t3), _mm_movehl_ps(t3, t1)]
                }};
            }
            let l = quad!(0);
            let h = quad!(4);
            [Sse(l[0]), Sse(l[1]), Sse(l[2]), Sse(l[3]), Sse(h[0]), Sse(h[1]), Sse(h[2]), Sse(h[3])]
        }
        #[inline(always)]
        unsafe fn scatter(b: *mut SBody, idx: *const u32, vx: Self, vy: Self, w: Self) {
            let z = _mm_setzero_ps();
            let (t0, t1) = (_mm_unpacklo_ps(vx.0, vy.0), _mm_unpackhi_ps(vx.0, vy.0));
            let (t2, t3) = (_mm_unpacklo_ps(w.0, z), _mm_unpackhi_ps(w.0, z));
            _mm_store_ps(b.add(*idx as usize) as *mut f32, _mm_movelh_ps(t0, t2));
            _mm_store_ps(b.add(*idx.add(1) as usize) as *mut f32, _mm_movehl_ps(t2, t0));
            _mm_store_ps(b.add(*idx.add(2) as usize) as *mut f32, _mm_movelh_ps(t1, t3));
            _mm_store_ps(b.add(*idx.add(3) as usize) as *mut f32, _mm_movehl_ps(t3, t1));
        }
    }

    /// Eight lanes with fused multiply-add.
    #[derive(Clone, Copy)]
    pub struct Avx(__m256);

    impl Wide for Avx {
        const N: usize = 8;
        #[inline(always)]
        unsafe fn splat(x: f32) -> Self {
            Avx(_mm256_set1_ps(x))
        }
        #[inline(always)]
        unsafe fn load(p: *const f32) -> Self {
            Avx(_mm256_loadu_ps(p))
        }
        #[inline(always)]
        unsafe fn store(self, p: *mut f32) {
            _mm256_storeu_ps(p, self.0)
        }
        #[inline(always)]
        unsafe fn add(self, o: Self) -> Self {
            Avx(_mm256_add_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn sub(self, o: Self) -> Self {
            Avx(_mm256_sub_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn mul(self, o: Self) -> Self {
            Avx(_mm256_mul_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn fma(self, b: Self, c: Self) -> Self {
            Avx(_mm256_fmadd_ps(self.0, b.0, c.0))
        }
        #[inline(always)]
        unsafe fn fnma(self, b: Self, c: Self) -> Self {
            Avx(_mm256_fnmadd_ps(self.0, b.0, c.0))
        }
        #[inline(always)]
        unsafe fn min(self, o: Self) -> Self {
            Avx(_mm256_min_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn max(self, o: Self) -> Self {
            Avx(_mm256_max_ps(self.0, o.0))
        }
        #[inline(always)]
        unsafe fn pos(self, a: Self, b: Self) -> Self {
            let m = _mm256_cmp_ps::<_CMP_GT_OQ>(self.0, _mm256_setzero_ps());
            Avx(_mm256_blendv_ps(b.0, a.0, m))
        }
        #[inline(always)]
        unsafe fn gather(b: *const SBody, idx: *const u32) -> [Self; 8] {
            macro_rules! row {
                ($i:expr) => {
                    _mm256_load_ps(b.add(*idx.add($i) as usize) as *const f32)
                };
            }
            let (r0, r1, r2, r3) = (row!(0), row!(1), row!(2), row!(3));
            let (r4, r5, r6, r7) = (row!(4), row!(5), row!(6), row!(7));
            let (t0, t1) = (_mm256_unpacklo_ps(r0, r1), _mm256_unpackhi_ps(r0, r1));
            let (t2, t3) = (_mm256_unpacklo_ps(r2, r3), _mm256_unpackhi_ps(r2, r3));
            let (t4, t5) = (_mm256_unpacklo_ps(r4, r5), _mm256_unpackhi_ps(r4, r5));
            let (t6, t7) = (_mm256_unpacklo_ps(r6, r7), _mm256_unpackhi_ps(r6, r7));
            let (u0, u1) = (_mm256_shuffle_ps::<0x44>(t0, t2), _mm256_shuffle_ps::<0xEE>(t0, t2));
            let (u2, u3) = (_mm256_shuffle_ps::<0x44>(t1, t3), _mm256_shuffle_ps::<0xEE>(t1, t3));
            let (u4, u5) = (_mm256_shuffle_ps::<0x44>(t4, t6), _mm256_shuffle_ps::<0xEE>(t4, t6));
            let (u6, u7) = (_mm256_shuffle_ps::<0x44>(t5, t7), _mm256_shuffle_ps::<0xEE>(t5, t7));
            [
                Avx(_mm256_permute2f128_ps::<0x20>(u0, u4)),
                Avx(_mm256_permute2f128_ps::<0x20>(u1, u5)),
                Avx(_mm256_permute2f128_ps::<0x20>(u2, u6)),
                Avx(_mm256_permute2f128_ps::<0x20>(u3, u7)),
                Avx(_mm256_permute2f128_ps::<0x31>(u0, u4)),
                Avx(_mm256_permute2f128_ps::<0x31>(u1, u5)),
                Avx(_mm256_permute2f128_ps::<0x31>(u2, u6)),
                Avx(_mm256_permute2f128_ps::<0x31>(u3, u7)),
            ]
        }
        #[inline(always)]
        unsafe fn scatter(b: *mut SBody, idx: *const u32, vx: Self, vy: Self, w: Self) {
            let z = _mm256_setzero_ps();
            let (t0, t1) = (_mm256_unpacklo_ps(vx.0, vy.0), _mm256_unpackhi_ps(vx.0, vy.0));
            let (t2, t3) = (_mm256_unpacklo_ps(w.0, z), _mm256_unpackhi_ps(w.0, z));
            let r0 = _mm256_shuffle_ps::<0x44>(t0, t2);
            let r1 = _mm256_shuffle_ps::<0xEE>(t0, t2);
            let r2 = _mm256_shuffle_ps::<0x44>(t1, t3);
            let r3 = _mm256_shuffle_ps::<0xEE>(t1, t3);
            macro_rules! put {
                ($i:expr, $v:expr) => {
                    _mm_store_ps(b.add(*idx.add($i) as usize) as *mut f32, $v)
                };
            }
            put!(0, _mm256_castps256_ps128(r0));
            put!(1, _mm256_castps256_ps128(r1));
            put!(2, _mm256_castps256_ps128(r2));
            put!(3, _mm256_castps256_ps128(r3));
            put!(4, _mm256_extractf128_ps::<1>(r0));
            put!(5, _mm256_extractf128_ps::<1>(r1));
            put!(6, _mm256_extractf128_ps::<1>(r2));
            put!(7, _mm256_extractf128_ps::<1>(r3));
        }
    }
}
