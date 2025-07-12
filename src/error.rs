use std::fmt;

#[derive(Debug, Clone)]
pub enum CalculatorError {
    InsufficientOperands {
        operator: &'static str,
        required: usize,
        found: usize,
    },
    DivisionByZero,
    InvalidNumber(String),
    InvalidOperator(String),
    InvalidOperation(&'static str),
    HelpRequested,
}

impl fmt::Display for CalculatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalculatorError::InsufficientOperands {
                operator,
                required,
                found,
            } => {
                write!(
                    f,
                    "Not enough operands for {operator}: required {required}, found {found}"
                )
            }
            CalculatorError::DivisionByZero => {
                write!(f, "Division by zero")
            }
            CalculatorError::InvalidNumber(token) => {
                write!(f, "Invalid number: {token}")
            }
            CalculatorError::InvalidOperator(token) => {
                write!(f, "Invalid operator: {token}")
            }
            CalculatorError::InvalidOperation(msg) => {
                write!(f, "Invalid operation: {msg}")
            }
            CalculatorError::HelpRequested => {
                write!(f, "Help requested")
            }
        }
    }
}

impl std::error::Error for CalculatorError {}

pub type CalculatorResult<T> = Result<T, CalculatorError>;
