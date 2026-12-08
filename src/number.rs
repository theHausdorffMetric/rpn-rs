//! The number type. All arithmetic goes through here.
//!
//! A number is either **exact**, a rational of arbitrary size, or
//! **approximate**, a decimal with a fixed number of significant digits.
//! Literals start exact (`0.1` is exactly 1/10). `+ - * /` and integer
//! powers keep exact values exact; `sqrt`, `ln`, `exp` and fractional powers
//! give approximate values, and an approximate operand makes the result
//! approximate.
//!
//! Approximate values are computed with [`GUARD_DIGITS`] more digits than the
//! precision asks for and rounded to the precision when shown, so rounding
//! in the last digits of a chain of operations does not show.
//!
//! Infinities and NaN never come out of this module: every such case is a
//! [`MathError`].

use crate::error::MathError;
use dashu_float::{Context, DBig, FpError, round::mode::HalfAway};
use dashu_int::ops::{BitTest, SquareRoot, UnsignedAbs};
use dashu_int::{IBig, UBig};
use dashu_ratio::RBig;
use std::fmt;
use std::str::FromStr;

type MathResult = std::result::Result<Number, MathError>;

/// Significant digits of approximate results unless changed with `prec`.
pub const DEFAULT_PRECISION: usize = 50;

/// Largest precision `prec` accepts: `ln` at 1,000 digits takes about 13 ms.
pub const MAX_PRECISION: usize = 1000;

/// Extra digits carried by approximate values beyond the precision shown.
pub const GUARD_DIGITS: usize = 10;

/// An exact value whose numerator or denominator would grow past this many
/// bits (about 1,230 decimal digits) becomes approximate instead.
const MAX_EXACT_BITS: usize = 4096;

/// Literals with a decimal exponent beyond this stay approximate, so that
/// `1e1000000000` never builds a billion-digit integer.
const MAX_EXACT_LITERAL_EXPONENT: isize = 1200;

/// Values shown in fixed notation have a decimal exponent of at least this...
const MIN_FIXED_EXPONENT: isize = -7;
/// ...and below this, unless they need few padding zeros (see `write_decimal`).
const MAX_FIXED_EXPONENT: isize = 21;

/// A value on the stack.
#[derive(Debug, Clone, PartialEq)]
pub struct Number(Repr);

#[derive(Debug, Clone, PartialEq)]
enum Repr {
    Exact(RBig),
    /// `value` carries `digits + GUARD_DIGITS` significant digits; it is
    /// shown rounded to `digits`.
    Approx {
        value: DBig,
        digits: usize,
    },
}

fn ctx(digits: usize) -> Context<HalfAway> {
    Context::new(digits + GUARD_DIGITS)
}

fn map_fp(e: FpError, domain: &'static str) -> MathError {
    match e {
        FpError::Overflow(_) | FpError::InfiniteInput => MathError::Overflow,
        FpError::Underflow(_) => MathError::Underflow,
        FpError::OutOfDomain | FpError::Indeterminate => MathError::Domain(domain),
        FpError::ZivRetryLimitExceeded => {
            MathError::Domain("result could not be rounded correctly")
        }
    }
}

/// Wraps an approximate result, turning infinities into errors.
fn approx(r: dashu_float::FpResult<DBig>, digits: usize, domain: &'static str) -> MathResult {
    let value = r.map_err(|e| map_fp(e, domain))?.value();
    if value.repr().is_infinite() {
        return Err(MathError::Overflow);
    }
    Ok(Number(Repr::Approx { value, digits }))
}

fn exact(r: RBig, digits: usize) -> Number {
    let too_big = r.numerator().unsigned_abs().bit_len() > MAX_EXACT_BITS
        || r.denominator().bit_len() > MAX_EXACT_BITS;
    if too_big {
        let value = rational_to_dbig(&r, digits);
        Number(Repr::Approx { value, digits })
    } else {
        Number(Repr::Exact(r))
    }
}

fn rational_to_dbig(r: &RBig, digits: usize) -> DBig {
    let n = DBig::from(r.numerator().clone());
    if r.denominator().is_one() {
        return n;
    }
    let d = DBig::from(r.denominator().clone());
    // A positive denominator never fails or overflows.
    ctx(digits)
        .div(n.repr(), d.repr())
        .map(|a| a.value())
        .unwrap_or(n)
}

/// Decimal exponent of the leading digit; `None` for zero.
fn lead(d: &DBig) -> Option<isize> {
    let r = d.repr();
    (!r.significand().is_zero()).then(|| r.exponent() + r.digits() as isize - 1)
}

/// A sum or difference of approximate values that is more than `digits`
/// places below its larger operand is rounding noise from the guard digits
/// (`1 3 / approx 3 * 1 -`), so it becomes zero.
fn cancel(result: Number, a: &DBig, b: &DBig, digits: usize) -> Number {
    let Repr::Approx { value, .. } = &result.0 else {
        return result;
    };
    match (lead(value), lead(a).max(lead(b))) {
        (Some(r), Some(operands)) if r < operands - digits as isize => Number(Repr::Approx {
            value: DBig::ZERO,
            digits,
        }),
        _ => result,
    }
}

/// Exact square root, if `x` is the square of a non-negative integer.
fn exact_sqrt(x: &UBig) -> Option<UBig> {
    let r = x.sqrt();
    (&r * &r == *x).then_some(r)
}

impl Number {
    /// Reads a token that [`is_literal`] accepted. `None` if it is out of range.
    pub(crate) fn parse(s: &str) -> Option<Number> {
        let d = DBig::from_str(s).ok()?;
        let repr = d.repr();
        let magnitude = repr.exponent().saturating_add(repr.digits() as isize);
        if repr.exponent().abs() > MAX_EXACT_LITERAL_EXPONENT
            || magnitude.abs() > MAX_EXACT_LITERAL_EXPONENT
        {
            let digits = repr.digits().max(1);
            return Some(Number(Repr::Approx { value: d, digits }));
        }
        RBig::try_from(d).ok().map(|r| Number(Repr::Exact(r)))
    }

    /// Whether the value is exact (a rational) rather than approximate.
    #[must_use]
    pub fn is_exact(&self) -> bool {
        matches!(self.0, Repr::Exact(_))
    }

    fn is_zero(&self) -> bool {
        match &self.0 {
            Repr::Exact(r) => r.is_zero(),
            Repr::Approx { value, .. } => value.repr().significand().is_zero(),
        }
    }

    fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Exact(r) => r.numerator() < &IBig::ZERO,
            Repr::Approx { value, .. } => value.repr().significand() < &IBig::ZERO,
        }
    }

    /// The value as an integer, if it is one (exact or approximate).
    fn to_integer(&self) -> Option<IBig> {
        match &self.0 {
            Repr::Exact(r) => r.is_int().then(|| r.numerator().clone()),
            Repr::Approx { value, .. } => {
                let int = value.to_int().value();
                (DBig::from(int.clone()) == *value).then_some(int)
            }
        }
    }

    fn to_dbig(&self, digits: usize) -> DBig {
        match &self.0 {
            Repr::Exact(r) => rational_to_dbig(r, digits),
            Repr::Approx { value, .. } => value.clone(),
        }
    }

    /// The same value, approximate at `digits` significant digits.
    pub(crate) fn approx(&self, digits: usize) -> Number {
        let value = self.to_dbig(digits);
        let value = value.with_precision(digits + GUARD_DIGITS).value();
        Number(Repr::Approx { value, digits })
    }

    pub(crate) fn add(&self, rhs: &Number, digits: usize) -> MathResult {
        match (&self.0, &rhs.0) {
            (Repr::Exact(a), Repr::Exact(b)) => Ok(exact(a + b, digits)),
            _ => {
                let (a, b) = (self.to_dbig(digits), rhs.to_dbig(digits));
                let sum = approx(ctx(digits).add(a.repr(), b.repr()), digits, "")?;
                Ok(cancel(sum, &a, &b, digits))
            }
        }
    }

    pub(crate) fn sub(&self, rhs: &Number, digits: usize) -> MathResult {
        match (&self.0, &rhs.0) {
            (Repr::Exact(a), Repr::Exact(b)) => Ok(exact(a - b, digits)),
            _ => {
                let (a, b) = (self.to_dbig(digits), rhs.to_dbig(digits));
                let difference = approx(ctx(digits).sub(a.repr(), b.repr()), digits, "")?;
                Ok(cancel(difference, &a, &b, digits))
            }
        }
    }

    pub(crate) fn mul(&self, rhs: &Number, digits: usize) -> MathResult {
        match (&self.0, &rhs.0) {
            (Repr::Exact(a), Repr::Exact(b)) => Ok(exact(a * b, digits)),
            _ => {
                let (a, b) = (self.to_dbig(digits), rhs.to_dbig(digits));
                approx(ctx(digits).mul(a.repr(), b.repr()), digits, "")
            }
        }
    }

    pub(crate) fn div(&self, rhs: &Number, digits: usize) -> MathResult {
        if rhs.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        match (&self.0, &rhs.0) {
            (Repr::Exact(a), Repr::Exact(b)) => Ok(exact(a / b, digits)),
            _ => {
                let (a, b) = (self.to_dbig(digits), rhs.to_dbig(digits));
                approx(ctx(digits).div(a.repr(), b.repr()), digits, "")
            }
        }
    }

    pub(crate) fn pow(&self, rhs: &Number, digits: usize) -> MathResult {
        const NEGATIVE_BASE: &str = "negative base needs an integer exponent";
        if self.is_zero() {
            return if rhs.is_negative() {
                Err(MathError::DivisionByZero)
            } else if rhs.is_zero() {
                Ok(Number::from(1))
            } else {
                Ok(Number::from(0))
            };
        }
        if let Some(k) = rhs.to_integer() {
            if let Repr::Exact(a) = &self.0
                && let Some(r) = exact_power(a, &k)
            {
                return Ok(exact(r, digits));
            }
            let a = self.to_dbig(digits);
            return approx(ctx(digits).powi(a.repr(), k), digits, NEGATIVE_BASE);
        }
        if self.is_negative() {
            return Err(MathError::Domain(NEGATIVE_BASE));
        }
        let (a, b) = (self.to_dbig(digits), rhs.to_dbig(digits));
        approx(
            ctx(digits).powf(a.repr(), b.repr(), None),
            digits,
            NEGATIVE_BASE,
        )
    }

    pub(crate) fn sqrt(&self, digits: usize) -> MathResult {
        if self.is_negative() {
            return Err(MathError::Domain("argument is negative"));
        }
        if let Repr::Exact(r) = &self.0
            && let (Some(n), Some(d)) = (
                exact_sqrt(&r.numerator().unsigned_abs()),
                exact_sqrt(r.denominator()),
            )
        {
            return Ok(Number(Repr::Exact(RBig::from_parts(n.into(), d))));
        }
        let x = self.to_dbig(digits);
        approx(ctx(digits).sqrt(x.repr()), digits, "argument is negative")
    }

    pub(crate) fn ln(&self, digits: usize) -> MathResult {
        const DOMAIN: &str = "argument is not positive";
        if self.is_negative() || self.is_zero() {
            return Err(MathError::Domain(DOMAIN));
        }
        if matches!(&self.0, Repr::Exact(r) if r.is_one()) {
            return Ok(Number::from(0));
        }
        let x = self.to_dbig(digits);
        approx(ctx(digits).ln(x.repr(), None), digits, DOMAIN)
    }

    pub(crate) fn exp(&self, digits: usize) -> MathResult {
        if matches!(&self.0, Repr::Exact(r) if r.is_zero()) {
            return Ok(Number::from(1));
        }
        let x = self.to_dbig(digits);
        approx(ctx(digits).exp(x.repr(), None), digits, "")
    }

    /// The value as a positive item count, if it is an exact one.
    pub(crate) fn to_count(&self) -> Option<usize> {
        match &self.0 {
            Repr::Exact(r) if r.is_int() => usize::try_from(r.numerator()).ok().filter(|&n| n >= 1),
            _ => None,
        }
    }
}

/// `a^k` exactly, unless the result would exceed [`MAX_EXACT_BITS`].
fn exact_power(a: &RBig, k: &IBig) -> Option<RBig> {
    let k = isize::try_from(k).ok()?;
    let bits = a
        .numerator()
        .unsigned_abs()
        .bit_len()
        .max(a.denominator().bit_len());
    // A lower bound on the result size; `exact` checks the real size after.
    if (bits - 1).checked_mul(k.unsigned_abs())? > MAX_EXACT_BITS {
        return None;
    }
    Some(a.pow(k))
}

impl From<i64> for Number {
    fn from(n: i64) -> Self {
        Number(Repr::Exact(RBig::from(n)))
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Exact(r) => match terminating_digits(r) {
                Some((negative, digits, exponent)) => {
                    write_decimal(f, negative, &digits, exponent, true)
                }
                None => write!(f, "{}/{}", r.numerator(), r.denominator()),
            },
            Repr::Approx { value, digits } => {
                let rounded = value.clone().with_precision(*digits).value();
                let (significand, exponent) = rounded.into_repr().into_parts();
                let negative = significand < IBig::ZERO;
                let digits = significand.unsigned_abs().to_string();
                write_decimal(f, negative, &digits, exponent, false)
            }
        }
    }
}

/// The decimal digits of `r` and the power of ten they are scaled by, if
/// `r` has a finite decimal expansion (its denominator is `2^a 5^b`).
fn terminating_digits(r: &RBig) -> Option<(bool, String, isize)> {
    let d = r.denominator();
    let twos = d.trailing_zeros().unwrap_or(0);
    let mut rest = d >> twos;
    let five = UBig::from(5u8);
    let mut fives = 0;
    while (&rest % &five).is_zero() {
        rest /= &five;
        fives += 1;
    }
    if !rest.is_one() {
        return None;
    }
    let scale = twos.max(fives);
    let n = r.numerator().unsigned_abs();
    let scaled = n * UBig::from(2u8).pow(scale - twos) * UBig::from(5u8).pow(scale - fives);
    let negative = r.numerator() < &IBig::ZERO;
    Some((negative, scaled.to_string(), -(scale as isize)))
}

/// Writes `±digits × 10^exponent` in fixed or scientific notation, without
/// trailing zeros after the decimal point. Fixed notation is used for
/// moderate exponents; beyond them, for an exact value as long as it needs
/// few padding zeros, for an approximate one as long as it needs none.
fn write_decimal(
    f: &mut fmt::Formatter<'_>,
    negative: bool,
    digits: &str,
    exponent: isize,
    exact: bool,
) -> fmt::Result {
    let trimmed = digits.trim_end_matches('0');
    if trimmed.is_empty() {
        return f.write_str("0");
    }
    let exponent = exponent + (digits.len() - trimmed.len()) as isize;
    let digits = trimmed;
    let len = digits.len() as isize;
    // Decimal exponent of the leading digit.
    let lead = exponent + len - 1;
    if negative {
        f.write_str("-")?;
    }
    // `exponent` is now the number of zeros fixed notation would append.
    let padding_ok = exponent <= 0 || (exact && exponent < MAX_FIXED_EXPONENT);
    if lead >= MIN_FIXED_EXPONENT && (lead < MAX_FIXED_EXPONENT || padding_ok) {
        if exponent >= 0 {
            f.write_str(digits)?;
            for _ in 0..exponent {
                f.write_str("0")?;
            }
        } else if lead >= 0 {
            let (int, frac) = digits.split_at((lead + 1) as usize);
            write!(f, "{int}.{frac}")?;
        } else {
            f.write_str("0.")?;
            for _ in 0..(-lead - 1) {
                f.write_str("0")?;
            }
            f.write_str(digits)?;
        }
        Ok(())
    } else {
        let (first, rest) = digits.split_at(1);
        f.write_str(first)?;
        if !rest.is_empty() {
            write!(f, ".{rest}")?;
        }
        write!(f, "e{lead}")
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

    fn num(s: &str) -> Number {
        Number::parse(s).unwrap()
    }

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

    #[test]
    fn literals_are_exact() {
        assert!(num("0.1").is_exact());
        assert_eq!(
            num("0.125"),
            Number(Repr::Exact(RBig::from_parts(1.into(), 8u8.into())))
        );
        assert_eq!(num("-5.5e-3").to_string(), "-0.0055");
        assert!(!num("1e100000").is_exact());
        assert_eq!(num("1e100000").to_string(), "1e100000");
    }

    #[test]
    fn display() {
        let cases = [
            ("0", "0"),
            ("-0", "0"),
            ("16", "16"),
            ("0.30", "0.3"),
            ("100", "100"),
            ("1e20", "100000000000000000000"),
            ("1e21", "1e21"),
            ("1.5e30", "1.5e30"),
            (
                "123456789012345678901234567890",
                "123456789012345678901234567890",
            ),
            ("0.0000001", "0.0000001"),
            ("0.00000001", "1e-8"),
            ("-2.5e-10", "-2.5e-10"),
        ];
        for (input, shown) in cases {
            assert_eq!(num(input).to_string(), shown, "{input}");
        }
    }

    #[test]
    fn fractions() {
        let third = num("1").div(&num("3"), 50).unwrap();
        assert_eq!(third.to_string(), "1/3");
        assert_eq!(third.mul(&num("3"), 50).unwrap().to_string(), "1");
        assert_eq!(num("-2").div(&num("6"), 50).unwrap().to_string(), "-1/3");
        assert_eq!(
            num("1").div(&num("1024"), 50).unwrap().to_string(),
            "0.0009765625"
        );
    }

    #[test]
    fn approximate_display_rounds_to_precision() {
        let two = num("2").sqrt(50).unwrap();
        assert!(!two.is_exact());
        assert_eq!(
            two.to_string(),
            "1.4142135623730950488016887242096980785696718753769"
        );
        assert_eq!(two.mul(&two, 50).unwrap().to_string(), "2");
        let big = num("2").approx(50).pow(&num("200"), 50).unwrap();
        assert_eq!(
            big.to_string(),
            "1.6069380442589902755419620923411626025222029937828e60"
        );
    }

    #[test]
    fn cancellation_below_precision_is_zero() {
        let third = num("1").div(&num("3"), 50).unwrap().approx(50);
        let one = third.mul(&num("3"), 50).unwrap();
        assert_eq!(one.sub(&num("1"), 50).unwrap().to_string(), "0");
        assert_eq!(num("-1").add(&one, 50).unwrap().to_string(), "0");
        // A small but real difference survives.
        let x = num("1").approx(50).add(&num("1e-40"), 50).unwrap();
        assert_eq!(x.sub(&num("1"), 50).unwrap().to_string(), "1e-40");
    }

    #[test]
    fn exact_powers_and_roots() {
        assert_eq!(num("2").pow(&num("-3"), 50).unwrap().to_string(), "0.125");
        assert_eq!(num("-2").pow(&num("3"), 50).unwrap().to_string(), "-8");
        assert_eq!(num("2").pow(&num("0"), 50).unwrap().to_string(), "1");
        assert_eq!(num("0.25").sqrt(50).unwrap().to_string(), "0.5");
        assert!(num("0.25").sqrt(50).unwrap().is_exact());
        assert!(!num("2").sqrt(50).unwrap().is_exact());
        assert_eq!(num("1").ln(50).unwrap(), Number::from(0));
        assert_eq!(num("0").exp(50).unwrap(), Number::from(1));
    }

    #[test]
    fn huge_exact_values_turn_approximate() {
        let r = num("9").pow(&num("387420489"), 50).unwrap();
        assert!(!r.is_exact());
        assert!(r.to_string().starts_with("4.2812"), "{r}");
        let big = num("2").pow(&num("4096"), 50).unwrap();
        assert!(!big.is_exact());
        let fits = num("2").pow(&num("4000"), 50).unwrap();
        assert!(fits.is_exact());
    }

    #[test]
    fn errors() {
        assert_eq!(num("1").div(&num("0"), 50), Err(MathError::DivisionByZero));
        assert_eq!(num("0").pow(&num("-1"), 50), Err(MathError::DivisionByZero));
        assert!(matches!(num("-1").sqrt(50), Err(MathError::Domain(_))));
        assert!(matches!(num("0").ln(50), Err(MathError::Domain(_))));
        assert!(matches!(
            num("-8").pow(&num("0.5"), 50),
            Err(MathError::Domain(_))
        ));
        assert_eq!(num("1e30").exp(50), Err(MathError::Overflow));
        assert_eq!(num("-1e30").exp(50), Err(MathError::Underflow));
        assert_eq!(num("9").pow(&num("1e30"), 50), Err(MathError::Overflow));
    }

    #[test]
    fn counts() {
        assert_eq!(num("3").to_count(), Some(3));
        assert_eq!(num("0").to_count(), None);
        assert_eq!(num("-1").to_count(), None);
        assert_eq!(num("2.5").to_count(), None);
        assert_eq!(num("1e300").to_count(), None);
        assert_eq!(num("3").approx(50).to_count(), None);
    }
}
