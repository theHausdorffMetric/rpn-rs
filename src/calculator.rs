//! The interpreter: evaluates lines against the calculator state.

use crate::error::{Error, Result};
use crate::number::{DEFAULT_PRECISION, Number};
use crate::token::{self, Token};
use crate::words::{self, Action, Control};

/// How many earlier states `undo` can return to.
const UNDO_LIMIT: usize = 100;

/// Everything a line can change. A line runs on a copy and is committed only
/// if every token succeeds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct State {
    pub stack: Vec<Number>,
    /// Significant digits of approximate results.
    pub precision: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            stack: Vec::new(),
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
    /// The line contained `exit` or `quit`; tokens after it were not run.
    pub exit: bool,
}

/// An RPN calculator: a stack of numbers and the history `undo` needs.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    state: State,
    history: Vec<State>,
}

impl Calculator {
    /// A calculator with an empty stack.
    pub fn new() -> Self {
        Self::default()
    }

    /// The stack, bottom first; the last item is the top.
    pub fn stack(&self) -> &[Number] {
        &self.state.stack
    }

    /// Significant digits shown for approximate results.
    pub fn precision(&self) -> usize {
        self.state.precision
    }

    /// Evaluates one line of whitespace-separated numbers and words.
    ///
    /// The line is transactional: if any token fails, the error is returned
    /// and the calculator is left exactly as it was.
    pub fn eval_line(&mut self, line: &str) -> Result<Outcome> {
        let mut work = self.state.clone();
        let mut outcome = Outcome::default();
        let mut undone = 0;
        for token in token::tokens(line) {
            match token? {
                Token::Number(n) => work.stack.push(n),
                Token::Word(name) => {
                    let word =
                        words::lookup(name).ok_or_else(|| Error::UnknownWord(name.to_string()))?;
                    if work.stack.len() < word.arity {
                        return Err(Error::StackUnderflow {
                            word: word.name,
                            required: word.arity,
                            found: work.stack.len(),
                        });
                    }
                    match word.action {
                        Action::Unary(f) => {
                            let x = work.pop(word.name)?;
                            let r = f(&work, &x).map_err(|error| Error::Math {
                                word: word.name,
                                error,
                            })?;
                            work.stack.push(r);
                        }
                        Action::Binary(f) => {
                            let b = work.pop(word.name)?;
                            let a = work.pop(word.name)?;
                            let r = f(&work, &a, &b).map_err(|error| Error::Math {
                                word: word.name,
                                error,
                            })?;
                            work.stack.push(r);
                        }
                        Action::Stack(f) => f(&mut work, word.name)?,
                        Action::Control(Control::Help) => outcome.help = true,
                        Action::Control(Control::Exit) => {
                            outcome.exit = true;
                            break;
                        }
                        Action::Control(Control::Undo) => {
                            let i = self
                                .history
                                .len()
                                .checked_sub(undone + 1)
                                .ok_or(Error::NothingToUndo)?;
                            work = self.history[i].clone();
                            undone += 1;
                        }
                    }
                }
            }
        }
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
