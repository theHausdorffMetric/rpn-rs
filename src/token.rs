//! Splitting a line into tokens.

use crate::error::{Error, Result};
use crate::number::{self, Number};

/// One whitespace-separated piece of a line.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token<'a> {
    Number(Number),
    /// A word or a variable name; looked up by the interpreter.
    Word(&'a str),
    /// `=name`: store the top item in a variable.
    Store(&'a str),
}

pub(crate) fn tokens(line: &str) -> impl Iterator<Item = Result<Token<'_>>> {
    line.split_whitespace().map(classify)
}

fn classify(s: &str) -> Result<Token<'_>> {
    if let Some(name) = s.strip_prefix('=') {
        Ok(Token::Store(name))
    } else if number::is_literal(s) {
        Number::parse(s)
            .map(Token::Number)
            .ok_or_else(|| Error::InvalidNumber(s.to_string()))
    } else {
        Ok(Token::Word(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_words() {
        let t: Vec<_> = tokens(" 1  -2.5 + sqrt -").collect::<Result<_>>().unwrap();
        assert_eq!(
            t,
            [
                Token::Number(Number::from(1)),
                Token::Number(Number::parse("-2.5").unwrap()),
                Token::Word("+"),
                Token::Word("sqrt"),
                Token::Word("-"),
            ]
        );
    }

    #[test]
    fn store() {
        let t: Vec<_> = tokens("=x =").collect::<Result<_>>().unwrap();
        assert_eq!(t, [Token::Store("x"), Token::Store("")]);
    }

    #[test]
    fn not_numbers_are_words() {
        let t: Vec<_> = tokens("nan inf foo").collect::<Result<_>>().unwrap();
        assert_eq!(
            t,
            [Token::Word("nan"), Token::Word("inf"), Token::Word("foo")]
        );
    }
}
