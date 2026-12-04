#[inline]
pub const fn abs(x: f64) -> f64 {
    x.abs()
}

#[inline]
pub fn sin(x: f64) -> f64 {
    x.sin()
}

#[inline]
pub fn cos(x: f64) -> f64 {
    x.cos()
}

#[inline]
pub fn sin_cos(x: f64) -> (f64, f64) {
    x.sin_cos()
}

#[inline]
pub fn tan(x: f64) -> f64 {
    x.tan()
}

#[inline]
pub fn asin(x: f64) -> f64 {
    x.asin()
}

#[inline]
pub fn acos(x: f64) -> f64 {
    x.acos()
}

#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}

#[inline]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

#[inline]
pub const fn round(x: f64) -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        x.round()
    }

    // round on wasm32 is kinda slow (no intrinsics for round away from 0.0).
    // `trunc` and `copysign` seems to have[1] so this implementation is faster.
    // Produces bit-equivalent results with the standard library every existing
    // f32, so ought to be safe for f64 as well (no issue observed for far).
    //
    // [1]: https://github.com/rust-lang/rust/issues/55107#issuecomment-431060764
    #[cfg(target_arch = "wasm32")]
    {
        let t = x.trunc();
        if (x - t).abs() >= 0.5 {
            t + 1_f64.copysign(x)
        } else {
            t
        }
    }
}

#[inline]
pub const fn mul_add(a: f64, b: f64, c: f64) -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        a.mul_add(b, c)
    }

    // FMA is more accurate than `a * b + c` (one rounding instead of two).
    // But on WASM, FMA is implemented in software using 128-bit arithmetic.
    // => This is 2–3x slower, which is too much for a marginal accuracy gain.
    #[cfg(target_arch = "wasm32")]
    #[expect(clippy::suboptimal_flops, reason = "FMA too slow on wasm32")]
    {
        a * b + c
    }
}
