//! A JSON number with the int / real tag its text gave it.

use std::fmt;
use std::hash::{Hash, Hasher};

/// A JSON number: a signed integer, an unsigned one past `i64::MAX`, or a real.
///
/// The tag is the token's: `1` is an integer and `1.0` a real, and a writer of the number
/// writes it back in the same form. An integer that fits `i64` is always held as one, so the
/// unsigned tag holds only `i64::MAX + 1 ..= u64::MAX`.
///
/// Two numbers are equal when they are the same number, exactly: two integers by their value,
/// an integer and a real only when the real has no fraction and is that integer (`1 == 1.0`,
/// but `2^53 + 1 != 2^53 as f64`), two reals as `f64`s (a NaN is equal to nothing, itself
/// included). Equality is transitive and agrees with [`Hash`].
#[derive(Clone, Copy)]
pub struct Number(N);

/// The three tags.
#[derive(Clone, Copy)]
enum N {
    I64(i64),
    /// Above `i64::MAX`.
    U64(u64),
    F64(f64),
}

impl Number {
    /// The number as an `f64`: an integer converted to the nearest one, which loses digits
    /// past 2^53.
    pub fn as_f64(&self) -> f64 {
        #[allow(
            clippy::cast_precision_loss,
            reason = "the nearest f64 is what the method promises"
        )]
        match self.0 {
            N::I64(n) => n as f64,
            N::U64(n) => n as f64,
            N::F64(x) => x,
        }
    }

    /// The number as an `i64` when it is one exactly: an integer in range, or a real with no
    /// fraction in range (`2.0` is `2`).
    pub fn as_i64(&self) -> Option<i64> {
        match self.0 {
            N::I64(n) => Some(n),
            // -2^63 ..< 2^63, both exact as f64.
            N::F64(x)
                if x.fract() == 0.0
                    && (-9.223_372_036_854_776e18..9.223_372_036_854_776e18).contains(&x) =>
            {
                #[allow(clippy::cast_possible_truncation, reason = "a whole number in range")]
                Some(x as i64)
            }
            N::U64(_) | N::F64(_) => None,
        }
    }

    /// The number as a `u64` when it is one exactly: an integer in range, or a real with no
    /// fraction in range.
    pub fn as_u64(&self) -> Option<u64> {
        match self.0 {
            N::I64(n) => u64::try_from(n).ok(),
            N::U64(n) => Some(n),
            // 0 ..< 2^64, both exact as f64.
            N::F64(x) if x.fract() == 0.0 && (0.0..1.844_674_407_370_955_2e19).contains(&x) =>
            {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a whole non-negative number in range"
                )]
                Some(x as u64)
            }
            N::F64(_) => None,
        }
    }

    /// The number as an `i32` when it is one exactly (see [`as_i64`](Self::as_i64)).
    pub fn as_i32(&self) -> Option<i32> {
        self.as_i64().and_then(|n| i32::try_from(n).ok())
    }

    /// The number as a `u32` when it is one exactly (see [`as_u64`](Self::as_u64)).
    pub fn as_u32(&self) -> Option<u32> {
        self.as_u64().and_then(|n| u32::try_from(n).ok())
    }

    /// Whether the number is an integer token (`1`, never `1.0`).
    pub fn is_integer(&self) -> bool {
        !self.is_float()
    }

    /// Whether the number is a real token (`1.0`, `1e3`, never `1`).
    pub fn is_float(&self) -> bool {
        matches!(self.0, N::F64(_))
    }

    /// The integer the number holds, signed or not, when it has the integer tag.
    pub(crate) fn integer(&self) -> Option<Integer> {
        match self.0 {
            N::I64(n) => Some(Integer::I64(n)),
            N::U64(n) => Some(Integer::U64(n)),
            N::F64(_) => None,
        }
    }

    pub(crate) const fn of_i64(n: i64) -> Self {
        Self(N::I64(n))
    }

    pub(crate) const fn of_u64(n: u64) -> Self {
        if n <= i64::MAX as u64 {
            #[allow(clippy::cast_possible_wrap, reason = "at most i64::MAX")]
            Self(N::I64(n as i64))
        } else {
            Self(N::U64(n))
        }
    }

    pub(crate) const fn of_f64(x: f64) -> Self {
        Self(N::F64(x))
    }
}

/// An integer of either tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Integer {
    I64(i64),
    U64(u64),
}

impl Number {
    /// The integer the number is exactly, whichever its tag: an integer, or a real with no
    /// fraction within `i64::MIN ..= u64::MAX`.
    fn exact_integer(&self) -> Option<i128> {
        match self.0 {
            N::I64(n) => Some(i128::from(n)),
            N::U64(n) => Some(i128::from(n)),
            // -2^63 ..< 2^64, both exact as f64.
            N::F64(x)
                if x.fract() == 0.0
                    && (-9.223_372_036_854_776e18..1.844_674_407_370_955_2e19).contains(&x) =>
            {
                #[allow(clippy::cast_possible_truncation, reason = "a whole number in range")]
                Some(x as i128)
            }
            N::F64(_) => None,
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self.0, other.0) {
            (N::F64(a), N::F64(b)) => a == b,
            // An integer and a real are equal only when the real is that very integer; going
            // through `f64` would make `2^53 + 1` equal to `2^53` and break transitivity.
            _ => match (self.exact_integer(), other.exact_integer()) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            },
        }
    }
}

/// A NaN is never equal to itself; no reader makes one, and no writer writes one.
impl Eq for Number {}

/// Equal numbers hash alike: the integer a number is exactly (`1.0` and `-0.0` included), else
/// the bits of the real.
impl Hash for Number {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if let Some(n) = self.exact_integer() {
            0_u8.hash(state);
            n.hash(state);
        } else {
            1_u8.hash(state);
            self.as_f64().to_bits().hash(state);
        }
    }
}

/// The number's value: an integer, or a whole real within 64 bits, as its digits (`1.0` shows
/// as `1`; the tag is [`is_float`](Number::is_float)'s to tell; the edges `-2^63`, `2^63` and
/// `2^64` as `i64::MIN`, `i64::MAX` and `u64::MAX`), another real as Rust spells an `f64`.
/// Pinned debug texts of the crate family hold numbers in this form.
impl fmt::Debug for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// 2^63 and 2^64, exact as `f64`.
        const I64_EDGE: f64 = 9_223_372_036_854_775_808.0;
        const U64_EDGE: f64 = 18_446_744_073_709_551_616.0;
        match self.0 {
            N::I64(n) => fmt::Debug::fmt(&n, f),
            N::U64(n) => fmt::Debug::fmt(&n, f),
            #[allow(clippy::cast_possible_truncation, reason = "saturating at the edge")]
            N::F64(x) if x.fract() == 0.0 && (-I64_EDGE..=I64_EDGE).contains(&x) => {
                fmt::Debug::fmt(&(x as i64), f)
            }
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "saturating at the edge"
            )]
            N::F64(x) if x.fract() == 0.0 && (0.0..=U64_EDGE).contains(&x) => {
                fmt::Debug::fmt(&(x as u64), f)
            }
            N::F64(x) => fmt::Debug::fmt(&x, f),
        }
    }
}

macro_rules! from_signed {
    ($($t:ty),*) => {$(
        impl From<$t> for Number {
            fn from(n: $t) -> Self {
                Self::of_i64(i64::from(n))
            }
        }
    )*};
}

macro_rules! from_unsigned {
    ($($t:ty),*) => {$(
        impl From<$t> for Number {
            fn from(n: $t) -> Self {
                Self::of_u64(u64::from(n))
            }
        }
    )*};
}

from_signed!(i8, i16, i32, i64);
from_unsigned!(u8, u16, u32, u64);

impl From<isize> for Number {
    fn from(n: isize) -> Self {
        #[allow(clippy::cast_possible_truncation, reason = "isize is at most 64 bits")]
        Self::of_i64(n as i64)
    }
}

impl From<usize> for Number {
    fn from(n: usize) -> Self {
        #[allow(clippy::cast_possible_truncation, reason = "usize is at most 64 bits")]
        Self::of_u64(n as u64)
    }
}

/// An integer past 64 bits is the real its digits read as, as the readers of the crate
/// family read such a token.
impl From<i128> for Number {
    fn from(n: i128) -> Self {
        if let Ok(n) = i64::try_from(n) {
            Self::of_i64(n)
        } else if let Ok(n) = u64::try_from(n) {
            Self::of_u64(n)
        } else {
            #[allow(clippy::cast_precision_loss, reason = "the real the digits read as")]
            Self::of_f64(n as f64)
        }
    }
}

/// An integer past 64 bits is the real its digits read as (see `From<i128>`).
impl From<u128> for Number {
    fn from(n: u128) -> Self {
        if let Ok(n) = u64::try_from(n) {
            Self::of_u64(n)
        } else {
            #[allow(clippy::cast_precision_loss, reason = "the real the digits read as")]
            Self::of_f64(n as f64)
        }
    }
}

impl From<f64> for Number {
    fn from(x: f64) -> Self {
        Self::of_f64(x)
    }
}

/// The `f64` the shortest decimal of `x` reads as (`0.1_f32` is `0.1`, not
/// `0.10000000149011612`): what a reader of the text written for `x` holds. A NaN or an
/// infinity is the `f64` of the same kind.
impl From<f32> for Number {
    fn from(x: f32) -> Self {
        Self::of_f64(crate::write::shortest_f64(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::DefaultHasher;

    fn hash_of(n: Number) -> u64 {
        let mut h = DefaultHasher::new();
        n.hash(&mut h);
        h.finish()
    }

    #[test]
    fn an_integer_past_2_pow_53_is_not_equal_to_the_real_beside_it() {
        let odd = Number::of_i64(9_007_199_254_740_993);
        let even = Number::of_i64(9_007_199_254_740_992);
        let real = Number::of_f64(9_007_199_254_740_992.0);
        assert_eq!(even, real);
        assert_ne!(odd, real, "an integer equals a real only exactly");
        assert_ne!(odd, even);
    }

    #[test]
    fn equal_numbers_hash_alike_across_tags() {
        let pairs = [
            (
                Number::of_u64(1 << 63),
                Number::of_f64(9_223_372_036_854_775_808.0),
            ),
            (Number::of_i64(1), Number::of_f64(1.0)),
            (Number::of_i64(0), Number::of_f64(-0.0)),
            (
                Number::of_i64(i64::MIN),
                Number::of_f64(-9_223_372_036_854_775_808.0),
            ),
        ];
        for (a, b) in pairs {
            assert_eq!(a, b);
            assert_eq!(hash_of(a), hash_of(b), "{a:?} and {b:?} hash alike");
        }
    }

    #[test]
    fn an_unsigned_integer_past_i64_differs_from_the_real_beside_it() {
        let a = Number::of_u64((1 << 63) + 1);
        let b = Number::of_f64(9_223_372_036_854_775_808.0);
        assert_ne!(a, b);
    }

    #[test]
    fn a_nan_is_equal_to_nothing() {
        let nan = Number::of_f64(f64::NAN);
        assert_ne!(nan, nan);
        assert_ne!(nan, Number::of_i64(0));
    }
}
