use crate::error::{CalculatorError, CalculatorResult};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operator {
    // Binary operators
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,

    // Stack manipulation
    Swap,
    Drop,
    Dup,
    Rot,
    Nrot,

    // Unary operators
    Exp,
    Ln,
    Sqrt,

    // Stack-wide operators
    Sum,
    
    // Special operators
    Help,
}

impl Operator {
    pub fn required_operands(&self) -> usize {
        match self {
            Operator::Add
            | Operator::Subtract
            | Operator::Multiply
            | Operator::Divide
            | Operator::Power
            | Operator::Swap
            | Operator::Nrot => 2,

            Operator::Rot => 3,

            Operator::Drop | Operator::Dup | Operator::Exp | Operator::Ln | Operator::Sqrt => 1,

            Operator::Sum | Operator::Help => 0, // Works on entire stack or no operands
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Operator::Add => "+",
            Operator::Subtract => "-",
            Operator::Multiply => "*",
            Operator::Divide => "/",
            Operator::Power => "pow",
            Operator::Swap => "swap",
            Operator::Drop => "drop",
            Operator::Dup => "dup",
            Operator::Rot => "rot",
            Operator::Nrot => "nrot",
            Operator::Exp => "exp",
            Operator::Ln => "ln",
            Operator::Sqrt => "sqrt",
            Operator::Sum => "sum",
            Operator::Help => "help",
        }
    }
}

impl FromStr for Operator {
    type Err = CalculatorError;

    fn from_str(s: &str) -> CalculatorResult<Self> {
        match s {
            "+" => Ok(Operator::Add),
            "-" => Ok(Operator::Subtract),
            "*" => Ok(Operator::Multiply),
            "/" => Ok(Operator::Divide),
            "pow" | "^" => Ok(Operator::Power),
            "swap" => Ok(Operator::Swap),
            "drop" => Ok(Operator::Drop),
            "dup" => Ok(Operator::Dup),
            "rot" => Ok(Operator::Rot),
            "nrot" => Ok(Operator::Nrot),
            "exp" => Ok(Operator::Exp),
            "ln" => Ok(Operator::Ln),
            "sqrt" => Ok(Operator::Sqrt),
            "sum" => Ok(Operator::Sum),
            "help" | "?" => Ok(Operator::Help),
            _ => Err(CalculatorError::InvalidOperator(s.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operator_from_str() {
        assert_eq!("+".parse::<Operator>().unwrap(), Operator::Add);
        assert_eq!("-".parse::<Operator>().unwrap(), Operator::Subtract);
        assert_eq!("*".parse::<Operator>().unwrap(), Operator::Multiply);
        assert_eq!("/".parse::<Operator>().unwrap(), Operator::Divide);
        assert_eq!("pow".parse::<Operator>().unwrap(), Operator::Power);
        assert_eq!("^".parse::<Operator>().unwrap(), Operator::Power);
        assert_eq!("swap".parse::<Operator>().unwrap(), Operator::Swap);
        assert_eq!("drop".parse::<Operator>().unwrap(), Operator::Drop);
        assert_eq!("dup".parse::<Operator>().unwrap(), Operator::Dup);
        assert_eq!("rot".parse::<Operator>().unwrap(), Operator::Rot);
        assert_eq!("nrot".parse::<Operator>().unwrap(), Operator::Nrot);
        assert_eq!("exp".parse::<Operator>().unwrap(), Operator::Exp);
        assert_eq!("ln".parse::<Operator>().unwrap(), Operator::Ln);
        assert_eq!("sqrt".parse::<Operator>().unwrap(), Operator::Sqrt);
        assert_eq!("sum".parse::<Operator>().unwrap(), Operator::Sum);
        assert_eq!("help".parse::<Operator>().unwrap(), Operator::Help);
        assert_eq!("?".parse::<Operator>().unwrap(), Operator::Help);
    }

    #[test]
    fn test_invalid_operator() {
        assert!(matches!(
            "invalid".parse::<Operator>(),
            Err(CalculatorError::InvalidOperator(_))
        ));
    }

    #[test]
    fn test_required_operands() {
        assert_eq!(Operator::Add.required_operands(), 2);
        assert_eq!(Operator::Subtract.required_operands(), 2);
        assert_eq!(Operator::Multiply.required_operands(), 2);
        assert_eq!(Operator::Divide.required_operands(), 2);
        assert_eq!(Operator::Power.required_operands(), 2);
        assert_eq!(Operator::Swap.required_operands(), 2);
        assert_eq!(Operator::Drop.required_operands(), 1);
        assert_eq!(Operator::Dup.required_operands(), 1);
        assert_eq!(Operator::Rot.required_operands(), 3);
        assert_eq!(Operator::Nrot.required_operands(), 2);
        assert_eq!(Operator::Exp.required_operands(), 1);
        assert_eq!(Operator::Ln.required_operands(), 1);
        assert_eq!(Operator::Sqrt.required_operands(), 1);
        assert_eq!(Operator::Sum.required_operands(), 0);
        assert_eq!(Operator::Help.required_operands(), 0);
    }

    #[test]
    fn test_operator_name() {
        assert_eq!(Operator::Add.name(), "+");
        assert_eq!(Operator::Subtract.name(), "-");
        assert_eq!(Operator::Multiply.name(), "*");
        assert_eq!(Operator::Divide.name(), "/");
        assert_eq!(Operator::Power.name(), "pow");
        assert_eq!(Operator::Swap.name(), "swap");
        assert_eq!(Operator::Drop.name(), "drop");
        assert_eq!(Operator::Dup.name(), "dup");
        assert_eq!(Operator::Rot.name(), "rot");
        assert_eq!(Operator::Nrot.name(), "nrot");
        assert_eq!(Operator::Exp.name(), "exp");
        assert_eq!(Operator::Ln.name(), "ln");
        assert_eq!(Operator::Sqrt.name(), "sqrt");
        assert_eq!(Operator::Sum.name(), "sum");
        assert_eq!(Operator::Help.name(), "help");
    }
}
