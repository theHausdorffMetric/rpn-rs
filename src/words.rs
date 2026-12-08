//! The dictionary: every word the calculator knows, in one table.
//!
//! Adding a word means adding one entry here; the interpreter's arity check,
//! the error messages and the help text all come from the entry.

use crate::calculator::State;
use crate::error::{Error, MathError, Result};
use crate::number::{MAX_PRECISION, Number};

type MathResult = std::result::Result<Number, MathError>;

/// What a word does once the interpreter has checked its arity.
pub(crate) enum Action {
    /// Pops one number and pushes the result.
    Unary(fn(&State, &Number) -> MathResult),
    /// Pops two numbers (`a b`, `b` on top) and pushes the result.
    Binary(fn(&State, &Number, &Number) -> MathResult),
    /// Rearranges the stack directly.
    Stack(fn(&mut State, &'static str) -> Result<()>),
    /// Acts on the session rather than the stack.
    Control(Control),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Control {
    Help,
    Variables,
    Undo,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    Arithmetic,
    Functions,
    Stack,
    Numbers,
    Session,
}

impl Group {
    const ALL: [Group; 5] = [
        Group::Arithmetic,
        Group::Functions,
        Group::Stack,
        Group::Numbers,
        Group::Session,
    ];

    fn title(self) -> &'static str {
        match self {
            Group::Arithmetic => "Arithmetic",
            Group::Functions => "Functions",
            Group::Stack => "Stack",
            Group::Numbers => "Numbers",
            Group::Session => "Session",
        }
    }
}

pub(crate) struct Word {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub group: Group,
    /// Stack items the word needs before it runs.
    pub arity: usize,
    /// Stack effect, Forth style: items before `--`, items after (top last).
    pub effect: &'static str,
    pub help: &'static str,
    pub action: Action,
}

impl Word {
    fn matches(&self, token: &str) -> bool {
        self.name.eq_ignore_ascii_case(token)
            || self.aliases.iter().any(|a| a.eq_ignore_ascii_case(token))
    }
}

/// Looks a word up by name or alias, ignoring ASCII case.
pub(crate) fn lookup(token: &str) -> Option<&'static Word> {
    WORDS.iter().find(|w| w.matches(token))
}

pub(crate) static WORDS: &[Word] = &[
    // Arithmetic
    Word {
        name: "+",
        aliases: &[],
        group: Group::Arithmetic,
        arity: 2,
        effect: "a b -- a+b",
        help: "add",
        action: Action::Binary(|s, a, b| a.add(b, s.precision)),
    },
    Word {
        name: "-",
        aliases: &[],
        group: Group::Arithmetic,
        arity: 2,
        effect: "a b -- a-b",
        help: "subtract",
        action: Action::Binary(|s, a, b| a.sub(b, s.precision)),
    },
    Word {
        name: "*",
        aliases: &[],
        group: Group::Arithmetic,
        arity: 2,
        effect: "a b -- a*b",
        help: "multiply",
        action: Action::Binary(|s, a, b| a.mul(b, s.precision)),
    },
    Word {
        name: "/",
        aliases: &[],
        group: Group::Arithmetic,
        arity: 2,
        effect: "a b -- a/b",
        help: "divide",
        action: Action::Binary(|s, a, b| a.div(b, s.precision)),
    },
    Word {
        name: "pow",
        aliases: &["^"],
        group: Group::Arithmetic,
        arity: 2,
        effect: "a b -- a^b",
        help: "power",
        action: Action::Binary(|s, a, b| a.pow(b, s.precision)),
    },
    Word {
        name: "sum",
        aliases: &[],
        group: Group::Arithmetic,
        arity: 1,
        effect: "x1 .. xn -- sum",
        help: "add up the whole stack",
        action: Action::Stack(sum),
    },
    // Functions
    Word {
        name: "sqrt",
        aliases: &[],
        group: Group::Functions,
        arity: 1,
        effect: "x -- sqrt(x)",
        help: "square root",
        action: Action::Unary(|s, x| x.sqrt(s.precision)),
    },
    Word {
        name: "exp",
        aliases: &[],
        group: Group::Functions,
        arity: 1,
        effect: "x -- e^x",
        help: "exponential",
        action: Action::Unary(|s, x| x.exp(s.precision)),
    },
    Word {
        name: "ln",
        aliases: &[],
        group: Group::Functions,
        arity: 1,
        effect: "x -- ln(x)",
        help: "natural logarithm",
        action: Action::Unary(|s, x| x.ln(s.precision)),
    },
    // Stack
    Word {
        name: "dup",
        aliases: &[],
        group: Group::Stack,
        arity: 1,
        effect: "a -- a a",
        help: "duplicate the top item",
        action: Action::Stack(|s, _| {
            s.stack.extend_from_within(s.stack.len() - 1..);
            Ok(())
        }),
    },
    Word {
        name: "drop",
        aliases: &[],
        group: Group::Stack,
        arity: 1,
        effect: "a --",
        help: "remove the top item",
        action: Action::Stack(|s, _| {
            s.stack.truncate(s.stack.len() - 1);
            Ok(())
        }),
    },
    Word {
        name: "swap",
        aliases: &[],
        group: Group::Stack,
        arity: 2,
        effect: "a b -- b a",
        help: "exchange the top two items",
        action: Action::Stack(|s, _| {
            top(s, 2).swap(0, 1);
            Ok(())
        }),
    },
    Word {
        name: "rot",
        aliases: &[],
        group: Group::Stack,
        arity: 3,
        effect: "a b c -- b c a",
        help: "move the third item to the top",
        action: Action::Stack(|s, _| {
            top(s, 3).rotate_left(1);
            Ok(())
        }),
    },
    Word {
        name: "-rot",
        aliases: &[],
        group: Group::Stack,
        arity: 3,
        effect: "a b c -- c a b",
        help: "move the top item to third place",
        action: Action::Stack(|s, _| {
            top(s, 3).rotate_right(1);
            Ok(())
        }),
    },
    Word {
        name: "roll",
        aliases: &[],
        group: Group::Stack,
        arity: 1,
        effect: "x1 .. xn n -- x2 .. xn x1",
        help: "move the n-th item to the top (3 roll = rot)",
        action: Action::Stack(|s, word| {
            roll_items(s, word)?.rotate_left(1);
            Ok(())
        }),
    },
    Word {
        name: "rolld",
        aliases: &[],
        group: Group::Stack,
        arity: 1,
        effect: "x1 .. xn n -- xn x1 .. xn-1",
        help: "move the top item down to the n-th place (3 rolld = -rot)",
        action: Action::Stack(|s, word| {
            roll_items(s, word)?.rotate_right(1);
            Ok(())
        }),
    },
    Word {
        name: "clear",
        aliases: &[],
        group: Group::Stack,
        arity: 0,
        effect: "x1 .. xn --",
        help: "empty the stack",
        action: Action::Stack(|s, _| {
            s.stack.clear();
            Ok(())
        }),
    },
    // Numbers
    Word {
        name: "approx",
        aliases: &[],
        group: Group::Numbers,
        arity: 1,
        effect: "x -- x~",
        help: "make the top item approximate",
        action: Action::Unary(|s, x| Ok(x.approx(s.precision))),
    },
    Word {
        name: "prec",
        aliases: &[],
        group: Group::Numbers,
        arity: 1,
        effect: "n --",
        help: "set the digits of approximate results (default 50, max 1000)",
        action: Action::Stack(|s, word| {
            let n = s.pop(word)?;
            s.precision =
                n.to_count()
                    .filter(|&n| n <= MAX_PRECISION)
                    .ok_or(Error::InvalidArgument {
                        word,
                        reason: "precision must be an integer from 1 to 1000",
                    })?;
            Ok(())
        }),
    },
    // Session
    Word {
        name: "undo",
        aliases: &[],
        group: Group::Session,
        arity: 0,
        effect: "",
        help: "return to the state before the previous line",
        action: Action::Control(Control::Undo),
    },
    Word {
        name: "vars",
        aliases: &[],
        group: Group::Session,
        arity: 0,
        effect: "",
        help: "list the variables",
        action: Action::Control(Control::Variables),
    },
    Word {
        name: "help",
        aliases: &["?"],
        group: Group::Session,
        arity: 0,
        effect: "",
        help: "show this help",
        action: Action::Control(Control::Help),
    },
    Word {
        name: "exit",
        aliases: &["quit"],
        group: Group::Session,
        arity: 0,
        effect: "",
        help: "leave the calculator",
        action: Action::Control(Control::Exit),
    },
];

/// The top `n` items; the caller has checked that the stack holds them.
fn top(s: &mut State, n: usize) -> &mut [Number] {
    let len = s.stack.len();
    &mut s.stack[len - n..]
}

/// Pops the count for `roll`/`rolld` and returns the items it covers.
fn roll_items<'s>(s: &'s mut State, word: &'static str) -> Result<&'s mut [Number]> {
    let count = s.pop(word)?;
    let n = count.to_count().ok_or(Error::InvalidArgument {
        word,
        reason: "count must be a positive integer",
    })?;
    if n > s.stack.len() {
        return Err(Error::StackUnderflow {
            word,
            required: n,
            found: s.stack.len(),
        });
    }
    Ok(top(s, n))
}

fn sum(s: &mut State, word: &'static str) -> Result<()> {
    let precision = s.precision;
    let mut items = std::mem::take(&mut s.stack).into_iter();
    let first = items.next().ok_or(Error::StackUnderflow {
        word,
        required: 1,
        found: 0,
    })?;
    let total = items.try_fold(first, |acc, x| acc.add(&x, precision));
    s.stack
        .push(total.map_err(|error| Error::Math { word, error })?);
    Ok(())
}

/// The help text, generated from the table.
#[must_use]
pub fn help_text() -> String {
    let mut out = String::new();
    let label = |w: &Word| {
        std::iter::once(w.name)
            .chain(w.aliases.iter().copied())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let width = WORDS.iter().map(|w| label(w).len()).max().unwrap_or(0);
    let effect_width = WORDS.iter().map(|w| w.effect.len()).max().unwrap_or(0);
    for group in Group::ALL {
        out.push_str(group.title());
        out.push_str(":\n");
        for w in WORDS.iter().filter(|w| w.group == group) {
            let line = format!(
                "  {:width$}  {:effect_width$}  {}",
                label(w),
                w.effect,
                w.help
            );
            out.push_str(line.trim_end());
            out.push('\n');
        }
    }
    out.push_str(
        "\nNumbers and words are separated by spaces; a line runs as a whole or,\n\
         on any error, not at all. Example: 5 3 + 2 *  gives 16.\n\
         \nVariables: =x moves the top item into x; x alone pushes its value again.\n\
         \nNumbers are exact fractions as long as possible (1 3 / gives 1/3, 0.1 0.2 +\n\
         gives 0.3). sqrt, exp, ln and fractional powers give approximate values with\n\
         the precision set by prec; an approximate operand makes the result approximate.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for w in WORDS {
            for name in std::iter::once(w.name).chain(w.aliases.iter().copied()) {
                assert!(seen.insert(name.to_ascii_lowercase()), "duplicate {name}");
            }
        }
    }

    #[test]
    fn names_are_not_numbers() {
        for w in WORDS {
            for name in std::iter::once(w.name).chain(w.aliases.iter().copied()) {
                assert!(!crate::number::is_literal(name), "{name}");
            }
        }
    }

    #[test]
    fn lookup_ignores_case() {
        assert_eq!(lookup("SQRT").map(|w| w.name), Some("sqrt"));
        assert_eq!(lookup("^").map(|w| w.name), Some("pow"));
        assert!(lookup("nrot").is_none());
    }

    #[test]
    fn help_lists_every_word() {
        let help = help_text();
        for w in WORDS {
            assert!(help.contains(w.help), "{}", w.name);
        }
    }
}
