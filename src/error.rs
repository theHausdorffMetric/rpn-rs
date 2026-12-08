//! Errors reported by the calculator.

use std::fmt;

/// A failed arithmetic operation, without the word that caused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MathError {
    /// Division by zero, including `0` raised to a negative power.
    DivisionByZero,
    /// The argument is outside the function's domain, e.g. `-1 sqrt`.
    Domain(&'static str),
    /// The result is too large to represent.
    Overflow,
    /// The result is too small to represent.
    Underflow,
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MathError::DivisionByZero => f.write_str("division by zero"),
            MathError::Domain(what) => write!(f, "{what}"),
            MathError::Overflow => f.write_str("result too large"),
            MathError::Underflow => f.write_str("result too small"),
        }
    }
}

impl std::error::Error for MathError {}

/// Why a line was rejected. A rejected line leaves the calculator unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A token that is neither a number, a known word nor a variable.
    UnknownWord(String),
    /// A token that looks like a number but cannot be read as one.
    InvalidNumber(String),
    /// A word needs more items than the stack holds.
    StackUnderflow {
        /// The word that failed.
        word: &'static str,
        /// Items the word needs.
        required: usize,
        /// Items the stack held.
        found: usize,
    },
    /// A word's argument has the wrong kind of value, e.g. `2.5 roll`.
    InvalidArgument {
        /// The word that failed.
        word: &'static str,
        /// What the argument should have been.
        reason: &'static str,
    },
    /// An arithmetic operation failed.
    Math {
        /// The word that failed.
        word: &'static str,
        /// What went wrong.
        error: MathError,
    },
    /// `undo` with no earlier line left to return to.
    NothingToUndo,
    /// `=name` where `name` is not a valid variable name.
    InvalidName(String),
    /// `=name` where `name` is a word of the dictionary.
    ReservedName(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownWord(w) => write!(f, "unknown word: {w}"),
            Error::InvalidNumber(t) => write!(f, "invalid number: {t}"),
            Error::StackUnderflow {
                word,
                required,
                found,
            } => {
                let items = if *required == 1 { "item" } else { "items" };
                write!(f, "{word}: needs {required} {items}, stack has {found}")
            }
            Error::InvalidArgument { word, reason } => write!(f, "{word}: {reason}"),
            Error::Math { word, error } => write!(f, "{word}: {error}"),
            Error::NothingToUndo => f.write_str("undo: nothing to undo"),
            Error::InvalidName(t) => write!(
                f,
                "invalid variable name: {t} (use a letter or _, then letters, digits or _)"
            ),
            Error::ReservedName(n) => write!(f, "cannot store into {n}: it is a word"),
        }
    }
}

impl std::error::Error for Error {}

/// Result alias for calculator operations.
pub type Result<T> = std::result::Result<T, Error>;
