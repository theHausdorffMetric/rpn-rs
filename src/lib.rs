//! A Reverse Polish Notation calculator.
//!
//! ```
//! use rpn::Calculator;
//!
//! let mut calc = Calculator::new();
//! calc.eval_line("5 3 + 2 *").unwrap();
//! assert_eq!(calc.stack()[0].to_string(), "16");
//!
//! // A failing line changes nothing.
//! assert!(calc.eval_line("1 0 /").is_err());
//! assert_eq!(calc.stack().len(), 1);
//! ```

mod calculator;
mod error;
mod number;
mod token;
mod words;

pub use calculator::{Calculator, Outcome};
pub use error::{Error, MathError, Result};
pub use number::Number;
pub use words::help_text;
