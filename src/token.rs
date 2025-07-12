use crate::error::CalculatorResult;
use crate::operator::Operator;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Operator(Operator),
}

impl FromStr for Token {
    type Err = crate::error::CalculatorError;

    fn from_str(s: &str) -> CalculatorResult<Self> {
        // Try to parse as operator first
        if let Ok(op) = s.parse::<Operator>() {
            return Ok(Token::Operator(op));
        }

        // Try to parse as number
        match s.parse::<f64>() {
            Ok(num) => Ok(Token::Number(num)),
            Err(_) => Err(crate::error::CalculatorError::InvalidNumber(s.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        assert!(matches!(
            "42".parse::<Token>().unwrap(),
            Token::Number(42.0)
        ));
        assert!(
            matches!("3.14159".parse::<Token>().unwrap(), Token::Number(x) if (x - 3.14159).abs() < 1e-10)
        );
        assert!(matches!(
            "-5.5".parse::<Token>().unwrap(),
            Token::Number(-5.5)
        ));
    }

    #[test]
    fn test_parse_operator() {
        assert!(matches!(
            "+".parse::<Token>().unwrap(),
            Token::Operator(Operator::Add)
        ));
        assert!(matches!(
            "sqrt".parse::<Token>().unwrap(),
            Token::Operator(Operator::Sqrt)
        ));
        assert!(matches!(
            "^".parse::<Token>().unwrap(),
            Token::Operator(Operator::Power)
        ));
    }

    #[test]
    fn test_parse_invalid() {
        assert!(matches!(
            "abc".parse::<Token>(),
            Err(crate::error::CalculatorError::InvalidNumber(_))
        ));
    }
}
