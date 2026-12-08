//! The number type. All arithmetic goes through here.

use crate::error::MathError;
use std::fmt;

type MathResult = std::result::Result<Number, MathError>;

/// A value on the stack.
#[derive(Debug, Clone, PartialEq)]
pub struct Number(f64);

impl Number {
    /// Reads a token that [`is_literal`] accepted. `None` if it is out of range.
    pub(crate) fn parse(s: &str) -> Option<Number> {
        s.parse::<f64>().ok().filter(|x| x.is_finite()).map(Number)
    }

    fn checked(x: f64) -> MathResult {
        if x.is_finite() {
            Ok(Number(x))
        } else if x.is_nan() {
            Err(MathError::Domain("result is not a real number"))
        } else {
            Err(MathError::Overflow)
        }
    }

    pub(crate) fn add(&self, rhs: &Number) -> MathResult {
        Self::checked(self.0 + rhs.0)
    }

    pub(crate) fn sub(&self, rhs: &Number) -> MathResult {
        Self::checked(self.0 - rhs.0)
    }

    pub(crate) fn mul(&self, rhs: &Number) -> MathResult {
        Self::checked(self.0 * rhs.0)
    }

    pub(crate) fn div(&self, rhs: &Number) -> MathResult {
        if rhs.0 == 0.0 {
            return Err(MathError::DivisionByZero);
        }
        Self::checked(self.0 / rhs.0)
    }

    pub(crate) fn pow(&self, rhs: &Number) -> MathResult {
        if self.0 == 0.0 && rhs.0 < 0.0 {
            return Err(MathError::DivisionByZero);
        }
        if self.0 < 0.0 && rhs.0.fract() != 0.0 {
            return Err(MathError::Domain("negative base needs an integer exponent"));
        }
        Self::checked(self.0.powf(rhs.0))
    }

    pub(crate) fn sqrt(&self) -> MathResult {
        if self.0 < 0.0 {
            return Err(MathError::Domain("argument is negative"));
        }
        Self::checked(self.0.sqrt())
    }

    pub(crate) fn ln(&self) -> MathResult {
        if self.0 <= 0.0 {
            return Err(MathError::Domain("argument is not positive"));
        }
        Self::checked(self.0.ln())
    }

    pub(crate) fn exp(&self) -> MathResult {
        Self::checked(self.0.exp())
    }

    /// The value as a positive item count, if it is one.
    pub(crate) fn to_count(&self) -> Option<usize> {
        let x = self.0;
        // `as` saturates; values beyond usize can never be a valid count anyway.
        (x >= 1.0 && x.fract() == 0.0).then_some(x as usize)
    }
}

impl From<i64> for Number {
    fn from(n: i64) -> Self {
        Number(n as f64)
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Whether a token is written as a number: an optional sign, digits with an
/// optional decimal point, and an optional exponent (`-1.5e-3`, `.5`, `2.`).
/// Everything else is a word, so `nan` and `inf` are never numbers.
pub(crate) fn is_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let digits = |i: &mut usize| {
        let start = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        *i - start
    };
    let mut mantissa = digits(&mut i);
    if b.get(i) == Some(&b'.') {
        i += 1;
        mantissa += digits(&mut i);
    }
    if mantissa == 0 {
        return false;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == b.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals() {
        for s in [
            "0", "42", "-5.5", "+3", ".5", "2.", "1e5", "-1.5E-3", "1e+2",
        ] {
            assert!(is_literal(s), "{s}");
        }
        for s in [
            "", "-", "+", ".", "e5", "1e", "1e+", "nan", "inf", "1.2.3", "--1", "1x",
        ] {
            assert!(!is_literal(s), "{s}");
        }
    }
}
