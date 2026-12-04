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
    // wasm32 has no round-half-away-from-zero instruction, so `f64::round`
    // becomes a libm call. `trunc` is native and `x - trunc(x)` is exact, so
    // this returns the same value for every input.
    #[cfg(target_arch = "wasm32")]
    {
        let t = x.trunc();
        if (x - t).abs() >= 0.5 {
            t + 1_f64.copysign(x)
        } else {
            t
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        x.round()
    }
}

#[inline]
pub const fn mul_add(a: f64, b: f64, c: f64) -> f64 {
    // wasm32 has no scalar FMA: `f64::mul_add` falls back to a software fma
    // built on 128-bit integer math, which dominated `LatLng::to_cell`.
    #[cfg(target_arch = "wasm32")]
    #[expect(clippy::suboptimal_flops, reason = "no hardware FMA on wasm32")]
    {
        a * b + c
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        a.mul_add(b, c)
    }
}
