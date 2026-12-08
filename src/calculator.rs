//! The interpreter: evaluates lines against the calculator state.

use crate::error::{Error, Result};
use crate::number::{DEFAULT_PRECISION, Number};
use crate::token::{self, Token};
use crate::words::{self, Action, Control, Word};
use std::collections::BTreeMap;

/// How many earlier states `undo` can return to.
const UNDO_LIMIT: usize = 100;

/// Everything a line can change. A line runs on a copy and is committed only
/// if every token succeeds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct State {
    pub stack: Vec<Number>,
    /// Named registers, set with `=name`.
    pub variables: BTreeMap<String, Number>,
    /// Significant digits of approximate results.
    pub precision: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            stack: Vec::new(),
            variables: BTreeMap::new(),
            precision: DEFAULT_PRECISION,
        }
    }
}

impl State {
    /// Pops the top item. Words call this only after the arity check.
    pub fn pop(&mut self, word: &'static str) -> Result<Number> {
        self.stack.pop().ok_or(Error::StackUnderflow {
            word,
            required: 1,
            found: 0,
        })
    }
}

/// What a successful line asks of the front end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Outcome {
    /// The line contained `help`; show [`help_text`](crate::help_text).
    pub help: bool,
    /// The line contained `vars`; show [`Calculator::variables`].
    pub variables: bool,
    /// The line contained `exit` or `quit`; tokens after it were not run.
    pub exit: bool,
}

/// An RPN calculator: a stack of numbers, named variables, the precision of
/// approximate results, and the history `undo` needs.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    state: State,
    history: Vec<State>,
}

/// Evaluation of one line in progress.
struct Line<'c> {
    history: &'c [State],
    work: State,
    outcome: Outcome,
    undone: usize,
}

impl Calculator {
    /// A calculator with an empty stack.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The stack, bottom first; the last item is the top.
    #[must_use]
    pub fn stack(&self) -> &[Number] {
        &self.state.stack
    }

    /// The variables and their values, in name order.
    pub fn variables(&self) -> impl Iterator<Item = (&str, &Number)> {
        self.state.variables.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Significant digits shown for approximate results.
    #[must_use]
    pub fn precision(&self) -> usize {
        self.state.precision
    }

    /// Evaluates one line of whitespace-separated numbers and words.
    ///
    /// The line is transactional: if any token fails, the error is returned
    /// and the calculator is left exactly as it was.
    ///
    /// # Errors
    ///
    /// Any [`Error`]: an unknown word or variable, a malformed number or
    /// variable name, too few items on the stack, an invalid argument such
    /// as `2.5 roll`, a failed operation such as `1 0 /`, or `undo` with
    /// nothing to undo.
    pub fn eval_line(&mut self, line: &str) -> Result<Outcome> {
        let mut run = Line {
            history: &self.history,
            work: self.state.clone(),
            outcome: Outcome::default(),
            undone: 0,
        };
        for token in token::tokens(line) {
            match token? {
                Token::Number(n) => run.work.stack.push(n),
                Token::Store(name) => run.store(name)?,
                Token::Word(name) => {
                    if let Some(word) = words::lookup(name) {
                        run.word(word)?;
                        if run.outcome.exit {
                            break;
                        }
                    } else {
                        run.recall(name)?;
                    }
                }
            }
        }
        let Line {
            work,
            outcome,
            undone,
            ..
        } = run;
        self.commit(work, undone);
        Ok(outcome)
    }

    fn commit(&mut self, work: State, undone: usize) {
        if undone > 0 {
            self.history.truncate(self.history.len() - undone);
        } else if work != self.state {
            if self.history.len() == UNDO_LIMIT {
                self.history.remove(0);
            }
            self.history.push(self.state.clone());
        }
        self.state = work;
    }
}

impl Line<'_> {
    fn word(&mut self, word: &'static Word) -> Result<()> {
        let work = &mut self.work;
        if work.stack.len() < word.arity {
            return Err(Error::StackUnderflow {
                word: word.name,
                required: word.arity,
                found: work.stack.len(),
            });
        }
        let math = |error| Error::Math {
            word: word.name,
            error,
        };
        match word.action {
            Action::Unary(f) => {
                let x = work.pop(word.name)?;
                let r = f(work, &x).map_err(math)?;
                work.stack.push(r);
            }
            Action::Binary(f) => {
                let b = work.pop(word.name)?;
                let a = work.pop(word.name)?;
                let r = f(work, &a, &b).map_err(math)?;
                work.stack.push(r);
            }
            Action::Stack(f) => f(work, word.name)?,
            Action::Control(Control::Help) => self.outcome.help = true,
            Action::Control(Control::Variables) => self.outcome.variables = true,
            Action::Control(Control::Exit) => self.outcome.exit = true,
            Action::Control(Control::Undo) => {
                let i = self
                    .history
                    .len()
                    .checked_sub(self.undone + 1)
                    .ok_or(Error::NothingToUndo)?;
                self.work = self.history[i].clone();
                self.undone += 1;
            }
        }
        Ok(())
    }

    /// `=name`: pops the top item into a variable.
    fn store(&mut self, name: &str) -> Result<()> {
        if !is_variable_name(name) {
            return Err(Error::InvalidName(format!("={name}")));
        }
        if words::lookup(name).is_some() {
            return Err(Error::ReservedName(name.to_string()));
        }
        let value = self.work.pop("=")?;
        self.work.variables.insert(name.to_string(), value);
        Ok(())
    }

    /// A bare name that is not a word: pushes the variable's value.
    fn recall(&mut self, name: &str) -> Result<()> {
        let value = self
            .work
            .variables
            .get(name)
            .ok_or_else(|| Error::UnknownWord(name.to_string()))?;
        self.work.stack.push(value.clone());
        Ok(())
    }
}

/// A letter or `_`, then letters, digits or `_`.
fn is_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
