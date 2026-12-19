//! Platform-independent float math for the simulation.
//!
//! Online peers (a Mac host, a Windows friend) step the same match and must agree
//! to the bit. Plain IEEE arithmetic (+ - * / and `sqrt`) already gives the same
//! result everywhere. The transcendental functions (`sin`, `cos`, `asin`, `powf`
//! and the rest) don't: `f32::sin` calls the platform's own C math library, and
//! macOS, Windows and Linux round some results differently. So the sim calls the
//! functions here, which use the pure-Rust `libm` crate and compute the same bits
//! on every platform. glam's `Vec2::from_angle` and friends go through `libm` too
//! (its `libm` feature, in Cargo.toml).
//!
//! The sign of a zero is not portable either: `f32::min(-0.0, 0.0)` is -0.0 on
//! arm64 and 0.0 on x86_64. Nothing in the sim may hang on it, so `sign` treats
//! both zeros as positive where `f32::signum` would not.
//!
//! A test below fails the build when sim code calls a platform math function.

/// Sine (radians).
#[inline]
pub fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

/// Cosine (radians).
#[inline]
pub fn cos(x: f32) -> f32 {
    libm::cosf(x)
}

/// Arcsine, in radians.
#[inline]
pub fn asin(x: f32) -> f32 {
    libm::asinf(x)
}

/// `x` raised to the power `y`.
#[inline]
pub fn powf(x: f32, y: f32) -> f32 {
    libm::powf(x, y)
}

/// The point at angle `a` (radians) on the unit circle.
#[inline]
pub fn unit(a: f32) -> macroquad::math::Vec2 {
    macroquad::math::vec2(cos(a), sin(a))
}

/// -1 for a negative `x`, else 1. Both zeros count as positive, so the answer
/// doesn't depend on which zero a platform's `min` returned.
#[inline]
pub fn sign(x: f32) -> f32 {
    if x < 0. {
        -1.
    } else {
        1.
    }
}

#[cfg(test)]
mod tests {
    /// The simulation's sources, with everything from their first test module on cut
    /// away (tests may use any math: they only build scenarios).
    fn sim_sources() -> Vec<(&'static str, &'static str)> {
        let files = [
            ("sim.rs", include_str!("sim.rs")),
            ("economy.rs", include_str!("economy.rs")),
            ("bot_items.rs", include_str!("bot_items.rs")),
            ("laning.rs", include_str!("laning.rs")),
            ("pings.rs", include_str!("pings.rs")),
            ("selfplay.rs", include_str!("selfplay.rs")),
            ("micro.rs", include_str!("micro.rs")),
            ("lockstep.rs", include_str!("lockstep.rs")),
            ("talents.rs", include_str!("talents.rs")),
            ("nav.rs", include_str!("nav.rs")),
            ("vision.rs", include_str!("vision.rs")),
            ("layout.rs", include_str!("layout.rs")),
            ("tiers.rs", include_str!("tiers.rs")),
            ("contract.rs", include_str!("contract.rs")),
            ("kit.rs", include_str!("kit.rs")),
            ("items.rs", include_str!("items.rs")),
        ];
        files
            .into_iter()
            .map(|(name, text)| {
                // the first `#[cfg(test)]` that opens a test module; a Windows
                // checkout may end its lines with CRLF, so skip any whitespace
                let cut = text
                    .match_indices("#[cfg(test)]")
                    .map(|(at, m)| at + m.len())
                    .find(|&end| text[end..].trim_start().starts_with("mod "))
                    .map(|end| end - "#[cfg(test)]".len())
                    .unwrap_or(text.len());
                (name, &text[..cut])
            })
            .collect()
    }

    #[test]
    fn sim_code_uses_only_portable_math() {
        const PLATFORM_MATH: [&str; 24] = [
            ".sin()",
            ".cos()",
            ".tan()",
            ".asin()",
            ".acos()",
            ".atan()",
            ".atan2(",
            ".sin_cos()",
            ".exp()",
            ".exp2()",
            ".exp_m1()",
            ".ln()",
            ".ln_1p()",
            ".log2()",
            ".log10()",
            ".powf(",
            ".powi(",
            ".hypot(",
            ".cbrt()",
            ".tanh()",
            ".mul_add(",
            ".signum()",
            ".angle_between(",
            ".to_angle()",
        ];
        let mut found = vec![];
        for (name, code) in sim_sources() {
            for (n, line) in code.lines().enumerate() {
                let line = line.split("//").next().unwrap_or("");
                for f in PLATFORM_MATH {
                    if line.contains(f) {
                        found.push(format!("{name}:{}: {f} in `{}`", n + 1, line.trim()));
                    }
                }
            }
        }
        assert!(
            found.is_empty(),
            "sim code must use crate::dmath (portable across macOS, Windows and Linux) \
             instead of the platform's math:\n{}",
            found.join("\n")
        );
    }

    #[test]
    fn portable_math_matches_the_platform_closely() {
        for k in 0..200 {
            let a = k as f32 * 0.0731 - 7.;
            assert!((super::sin(a) - a.sin()).abs() < 1e-6);
            assert!((super::cos(a) - a.cos()).abs() < 1e-6);
        }
        assert!((super::asin(0.5) - 0.5f32.asin()).abs() < 1e-6);
        assert!((super::powf(0.9, 3.) - 0.729).abs() < 1e-6);
        assert_eq!(
            (super::sign(-0.0), super::sign(0.0), super::sign(-2.)),
            (1., 1., -1.)
        );
    }
}
