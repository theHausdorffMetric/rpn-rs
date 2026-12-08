//! A Reverse Polish Notation calculator with exact fractions and
//! arbitrary-precision decimals.
//!
//! This is the library behind the `rpn` command. It evaluates lines and does
//! no I/O: [`Calculator::eval_line`] runs one line and returns an
//! [`Outcome`] that tells the front end whether the line asked for help,
//! for the variable list or to exit.
//!
//! ```
//! use rpn_rs::Calculator;
//!
//! let mut calc = Calculator::new();
//! calc.eval_line("5 3 + 2 *").unwrap();
//! assert_eq!(calc.stack()[0].to_string(), "16");
//!
//! // Numbers stay exact as long as possible.
//! calc.eval_line("clear 1 3 /").unwrap();
//! assert_eq!(calc.stack()[0].to_string(), "1/3");
//! calc.eval_line("3 *").unwrap();
//! assert_eq!(calc.stack()[0].to_string(), "1");
//!
//! // Square roots, logarithms and exponentials are approximate,
//! // to 50 significant digits unless `prec` says otherwise.
//! calc.eval_line("clear 2 sqrt").unwrap();
//! assert_eq!(
//!     calc.stack()[0].to_string(),
//!     "1.4142135623730950488016887242096980785696718753769"
//! );
//!
//! // A failing line changes nothing.
//! assert!(calc.eval_line("1 0 /").is_err());
//! assert_eq!(calc.stack().len(), 1);
//! ```
//!
//! [`help_text`] lists every word.

#![warn(missing_docs)]

mod calculator;
mod error;
mod number;
mod token;
mod words;

pub use calculator::{Calculator, Outcome};
pub use error::{Error, MathError, Result};
pub use number::Number;
pub use words::help_text;
