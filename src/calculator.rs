use crate::error::{CalculatorError, CalculatorResult};
use crate::operator::Operator;

pub struct RpnCalculator {
    stack: Vec<f64>,
}

impl RpnCalculator {
    pub fn new() -> Self {
        Self { stack: Vec::new() }
    }

    pub fn push(&mut self, value: f64) {
        self.stack.push(value);
    }

    pub fn stack(&self) -> &[f64] {
        &self.stack
    }

    pub fn clear(&mut self) {
        self.stack.clear();
    }

    pub fn apply_operator(&mut self, op: Operator) -> CalculatorResult<()> {
        match op {
            Operator::Add => self.binary_op(|a, b| a + b),
            Operator::Subtract => self.binary_op(|a, b| a - b),
            Operator::Multiply => self.binary_op(|a, b| a * b),
            Operator::Divide => self.divide(),
            Operator::Power => self.binary_op(|a, b| a.powf(b)),
            Operator::Swap => self.swap(),
            Operator::Drop => self.drop(),
            Operator::Exp => self.unary_op(|a| a.exp()),
            Operator::Ln => self.ln(),
            Operator::Sqrt => self.sqrt(),
            Operator::Sum => self.sum(),
            Operator::Help => Err(CalculatorError::HelpRequested),
        }
    }

    fn binary_op<F>(&mut self, f: F) -> CalculatorResult<()>
    where
        F: FnOnce(f64, f64) -> f64,
    {
        if self.stack.len() < 2 {
            return Err(CalculatorError::InsufficientOperands {
                operator: "binary operation",
                required: 2,
                found: self.stack.len(),
            });
        }

        let b = self.stack.pop().unwrap();
        let a = self.stack.pop().unwrap();
        self.stack.push(f(a, b));
        Ok(())
    }

    fn unary_op<F>(&mut self, f: F) -> CalculatorResult<()>
    where
        F: FnOnce(f64) -> f64,
    {
        if self.stack.is_empty() {
            return Err(CalculatorError::InsufficientOperands {
                operator: "unary operation",
                required: 1,
                found: 0,
            });
        }

        let a = self.stack.pop().unwrap();
        self.stack.push(f(a));
        Ok(())
    }

    fn divide(&mut self) -> CalculatorResult<()> {
        if self.stack.len() < 2 {
            return Err(CalculatorError::InsufficientOperands {
                operator: "/",
                required: 2,
                found: self.stack.len(),
            });
        }

        let b = self.stack.pop().unwrap();
        let a = self.stack.pop().unwrap();

        if b == 0.0 {
            self.stack.push(a);
            self.stack.push(b);
            return Err(CalculatorError::DivisionByZero);
        }

        self.stack.push(a / b);
        Ok(())
    }

    fn swap(&mut self) -> CalculatorResult<()> {
        if self.stack.len() < 2 {
            return Err(CalculatorError::InsufficientOperands {
                operator: "swap",
                required: 2,
                found: self.stack.len(),
            });
        }

        let len = self.stack.len();
        self.stack.swap(len - 2, len - 1);
        Ok(())
    }

    fn drop(&mut self) -> CalculatorResult<()> {
        if self.stack.is_empty() {
            return Err(CalculatorError::InsufficientOperands {
                operator: "drop",
                required: 1,
                found: 0,
            });
        }

        self.stack.pop();
        Ok(())
    }

    fn ln(&mut self) -> CalculatorResult<()> {
        if self.stack.is_empty() {
            return Err(CalculatorError::InsufficientOperands {
                operator: "ln",
                required: 1,
                found: 0,
            });
        }

        let a = self.stack.pop().unwrap();
        if a <= 0.0 {
            self.stack.push(a);
            return Err(CalculatorError::InvalidOperation(
                "ln of non-positive number",
            ));
        }

        self.stack.push(a.ln());
        Ok(())
    }

    fn sqrt(&mut self) -> CalculatorResult<()> {
        if self.stack.is_empty() {
            return Err(CalculatorError::InsufficientOperands {
                operator: "sqrt",
                required: 1,
                found: 0,
            });
        }

        let a = self.stack.pop().unwrap();
        if a < 0.0 {
            self.stack.push(a);
            return Err(CalculatorError::InvalidOperation("sqrt of negative number"));
        }

        self.stack.push(a.sqrt());
        Ok(())
    }

    fn sum(&mut self) -> CalculatorResult<()> {
        if self.stack.is_empty() {
            return Err(CalculatorError::InsufficientOperands {
                operator: "sum",
                required: 1,
                found: 0,
            });
        }

        let sum: f64 = self.stack.iter().sum();
        self.stack.clear();
        self.stack.push(sum);
        Ok(())
    }
}

impl Default for RpnCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operator::Operator;

    #[test]
    fn test_push_and_stack() {
        let mut calc = RpnCalculator::new();
        calc.push(5.0);
        calc.push(3.0);
        assert_eq!(calc.stack(), &[5.0, 3.0]);
    }

    #[test]
    fn test_addition() {
        let mut calc = RpnCalculator::new();
        calc.push(5.0);
        calc.push(3.0);
        assert!(calc.apply_operator(Operator::Add).is_ok());
        assert_eq!(calc.stack(), &[8.0]);
    }

    #[test]
    fn test_subtraction() {
        let mut calc = RpnCalculator::new();
        calc.push(10.0);
        calc.push(3.0);
        assert!(calc.apply_operator(Operator::Subtract).is_ok());
        assert_eq!(calc.stack(), &[7.0]);
    }

    #[test]
    fn test_multiplication() {
        let mut calc = RpnCalculator::new();
        calc.push(4.0);
        calc.push(5.0);
        assert!(calc.apply_operator(Operator::Multiply).is_ok());
        assert_eq!(calc.stack(), &[20.0]);
    }

    #[test]
    fn test_division() {
        let mut calc = RpnCalculator::new();
        calc.push(20.0);
        calc.push(4.0);
        assert!(calc.apply_operator(Operator::Divide).is_ok());
        assert_eq!(calc.stack(), &[5.0]);
    }

    #[test]
    fn test_division_by_zero() {
        let mut calc = RpnCalculator::new();
        calc.push(5.0);
        calc.push(0.0);
        assert!(matches!(
            calc.apply_operator(Operator::Divide),
            Err(CalculatorError::DivisionByZero)
        ));
        // Stack should be restored
        assert_eq!(calc.stack(), &[5.0, 0.0]);
    }

    #[test]
    fn test_power() {
        let mut calc = RpnCalculator::new();
        calc.push(2.0);
        calc.push(3.0);
        assert!(calc.apply_operator(Operator::Power).is_ok());
        assert_eq!(calc.stack(), &[8.0]);
    }

    #[test]
    fn test_swap() {
        let mut calc = RpnCalculator::new();
        calc.push(1.0);
        calc.push(2.0);
        assert!(calc.apply_operator(Operator::Swap).is_ok());
        assert_eq!(calc.stack(), &[2.0, 1.0]);
    }

    #[test]
    fn test_drop() {
        let mut calc = RpnCalculator::new();
        calc.push(1.0);
        calc.push(2.0);
        assert!(calc.apply_operator(Operator::Drop).is_ok());
        assert_eq!(calc.stack(), &[1.0]);
    }

    #[test]
    fn test_sqrt() {
        let mut calc = RpnCalculator::new();
        calc.push(16.0);
        assert!(calc.apply_operator(Operator::Sqrt).is_ok());
        assert_eq!(calc.stack(), &[4.0]);
    }

    #[test]
    fn test_sqrt_negative() {
        let mut calc = RpnCalculator::new();
        calc.push(-4.0);
        assert!(matches!(
            calc.apply_operator(Operator::Sqrt),
            Err(CalculatorError::InvalidOperation(_))
        ));
        // Stack should be restored
        assert_eq!(calc.stack(), &[-4.0]);
    }

    #[test]
    fn test_ln() {
        let mut calc = RpnCalculator::new();
        calc.push(std::f64::consts::E);
        assert!(calc.apply_operator(Operator::Ln).is_ok());
        assert!((calc.stack()[0] - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_ln_non_positive() {
        let mut calc = RpnCalculator::new();
        calc.push(0.0);
        assert!(matches!(
            calc.apply_operator(Operator::Ln),
            Err(CalculatorError::InvalidOperation(_))
        ));
        assert_eq!(calc.stack(), &[0.0]);
    }

    #[test]
    fn test_exp() {
        let mut calc = RpnCalculator::new();
        calc.push(1.0);
        assert!(calc.apply_operator(Operator::Exp).is_ok());
        assert!((calc.stack()[0] - std::f64::consts::E).abs() < 1e-10);
    }

    #[test]
    fn test_sum() {
        let mut calc = RpnCalculator::new();
        calc.push(1.0);
        calc.push(2.0);
        calc.push(3.0);
        calc.push(4.0);
        assert!(calc.apply_operator(Operator::Sum).is_ok());
        assert_eq!(calc.stack(), &[10.0]);
    }

    #[test]
    fn test_insufficient_operands() {
        let mut calc = RpnCalculator::new();
        calc.push(5.0);
        assert!(matches!(
            calc.apply_operator(Operator::Add),
            Err(CalculatorError::InsufficientOperands { .. })
        ));
    }

    #[test]
    fn test_complex_calculation() {
        let mut calc = RpnCalculator::new();
        // Calculate: (5 + 3) * 2 - 1
        calc.push(5.0);
        calc.push(3.0);
        calc.apply_operator(Operator::Add).unwrap();
        calc.push(2.0);
        calc.apply_operator(Operator::Multiply).unwrap();
        calc.push(1.0);
        calc.apply_operator(Operator::Subtract).unwrap();
        assert_eq!(calc.stack(), &[15.0]);
    }

    #[test]
    fn test_help_operator() {
        let mut calc = RpnCalculator::new();
        calc.push(5.0);
        calc.push(3.0);
        assert!(matches!(
            calc.apply_operator(Operator::Help),
            Err(CalculatorError::HelpRequested)
        ));
        // Stack should remain unchanged
        assert_eq!(calc.stack(), &[5.0, 3.0]);
    }
}
