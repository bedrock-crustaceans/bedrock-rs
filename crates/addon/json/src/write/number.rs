//! The spelling of a float, shared by both backends: the text backend writes the digits, the
//! value backend holds the number they read as.

use std::fmt::{self, Write as _};

use super::{Floats, Scalar};

/// The shortest decimal of a float that reads back as the same float, as Rust's `Debug`
/// spells it (`1.0`, `0.1`, `1e-7`), held without an allocation.
#[derive(Clone, Copy)]
pub(super) struct Digits {
    bytes: [u8; Self::CAPACITY],
    len: usize,
}

impl Digits {
    /// The bytes held. `Debug` spells a finite `f32` in positional form from `1e-5` up to
    /// below `1e16` and with an exponent beyond: the longest is 20 bytes
    /// (`-10000000000000000.0`; the exponent form takes at most 15, `-1.17549435e-38`), so 32
    /// leave room for any.
    const CAPACITY: usize = 32;

    /// The digits of `x`, which is finite.
    pub(super) fn of(x: f32) -> Self {
        debug_assert!(x.is_finite(), "a float with no digits");
        let mut digits = Self {
            bytes: [0; Self::CAPACITY],
            len: 0,
        };
        let written = write!(digits, "{x:?}");
        debug_assert!(
            written.is_ok(),
            "{x:?} takes more than {} bytes",
            Self::CAPACITY
        );
        digits
    }

    /// The digits as text: whole strings were copied in, so the bytes are valid UTF-8.
    pub(super) fn as_str(&self) -> &str {
        let text = std::str::from_utf8(&self.bytes[..self.len]);
        debug_assert!(text.is_ok(), "digits that are no text");
        text.unwrap_or("")
    }
}

impl fmt::Write for Digits {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        let slot = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
        slot.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl fmt::Debug for Digits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The scalar a finite `x` is written as by the rule `floats`.
///
/// A real is the shortest decimal of the `f32` (never the widened `f64`'s digits), and the
/// value backend holds the `f64` that decimal reads as, which is what a reader of the text
/// holds. Under [`Floats::Whole`] a whole number below `9e15` in magnitude is an integer, but a
/// negative zero, which stays `-0.0` (an integer has no sign to keep).
pub(super) fn of_f32(x: f32, floats: Floats) -> Scalar<'static> {
    if floats == Floats::Whole {
        if x == 0.0 && x.is_sign_negative() {
            return Scalar::F64(-0.0);
        }
        if x.fract() == 0.0 && x.abs() < 9.0e15 {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a whole number below 9e15 is its own integer"
            )]
            return Scalar::I64(f64::from(x) as i64);
        }
    }
    let digits = Digits::of(x);
    // `Debug` of a finite float is a decimal that parses; the widened float is only what the
    // impossible failure would fall back to.
    let read = digits.as_str().parse::<f64>();
    debug_assert!(read.is_ok(), "{x:?} does not read back");
    let read = read.unwrap_or_else(|_| f64::from(x));
    Scalar::Real(digits, read)
}

/// The `f64` the shortest decimal of `x` reads as: what a reader of the text written for `x`
/// holds. A NaN or an infinity is the `f64` of the same kind.
pub(crate) fn shortest_f64(x: f32) -> f64 {
    if !x.is_finite() {
        return f64::from(x);
    }
    let read = Digits::of(x).as_str().parse::<f64>();
    debug_assert!(read.is_ok(), "{x:?} does not read back");
    read.unwrap_or_else(|_| f64::from(x))
}

#[cfg(test)]
mod tests {
    use super::Digits;

    /// No finite `f32` takes more bytes than the buffer holds: a spread over every exponent,
    /// and the extremes.
    #[test]
    fn the_digits_of_any_finite_float_fit() {
        let spread = (0..=u32::MAX).step_by(4099).map(f32::from_bits);
        let extremes = [
            f32::MAX,
            f32::MIN,
            f32::MIN_POSITIVE,
            -f32::MIN_POSITIVE,
            1e16,
            9.999_999e15,
        ];
        let longest = spread
            .chain(extremes)
            .filter(|x| x.is_finite())
            .map(|x| Digits::of(x).as_str().len())
            .max();
        assert!(longest.is_some_and(|len| len <= 20), "longest: {longest:?}");
    }
}
