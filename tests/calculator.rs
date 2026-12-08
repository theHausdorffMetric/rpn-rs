use rpn::{Calculator, Error, MathError};

/// Evaluates `line` on a fresh calculator and returns the stack as text.
fn eval(line: &str) -> Vec<String> {
    let mut calc = Calculator::new();
    calc.eval_line(line)
        .unwrap_or_else(|e| panic!("{line}: {e}"));
    shown(&calc)
}

fn shown(calc: &Calculator) -> Vec<String> {
    calc.stack().iter().map(ToString::to_string).collect()
}

fn err(line: &str) -> Error {
    Calculator::new().eval_line(line).unwrap_err()
}

#[test]
fn arithmetic() {
    assert_eq!(eval("5 3 +"), ["8"]);
    assert_eq!(eval("10 3 -"), ["7"]);
    assert_eq!(eval("4 5 *"), ["20"]);
    assert_eq!(eval("20 4 /"), ["5"]);
    assert_eq!(eval("2 3 pow"), ["8"]);
    assert_eq!(eval("2 3 ^"), ["8"]);
    assert_eq!(eval("1 2 3 4 sum"), ["10"]);
    assert_eq!(eval("5 3 + 2 * 1 -"), ["15"]);
}

#[test]
fn functions() {
    assert_eq!(eval("16 sqrt"), ["4"]);
    assert_eq!(eval("0 exp"), ["1"]);
    assert_eq!(eval("1 ln"), ["0"]);
}

#[test]
fn words_ignore_case() {
    assert_eq!(eval("16 SQRT"), ["4"]);
}

#[test]
fn stack_words() {
    assert_eq!(eval("1 2 swap"), ["2", "1"]);
    assert_eq!(eval("1 2 drop"), ["1"]);
    assert_eq!(eval("5 dup"), ["5", "5"]);
    assert_eq!(eval("1 2 3 clear 4"), ["4"]);
}

#[test]
fn rot_follows_forth() {
    assert_eq!(eval("1 2 3 rot"), ["2", "3", "1"]);
    assert_eq!(eval("7 1 2 3 rot"), ["7", "2", "3", "1"]);
    assert_eq!(eval("1 2 3 -rot"), ["3", "1", "2"]);
    assert_eq!(eval("1 2 3 rot -rot"), ["1", "2", "3"]);
}

#[test]
fn roll_counts_items_hp_style() {
    assert_eq!(eval("1 2 3 4 4 roll"), ["2", "3", "4", "1"]);
    assert_eq!(eval("1 2 3 3 roll"), eval("1 2 3 rot"));
    assert_eq!(eval("1 2 2 roll"), eval("1 2 swap"));
    assert_eq!(eval("1 2 1 roll"), ["1", "2"]);
    assert_eq!(eval("7 1 2 3 4 4 roll"), ["7", "2", "3", "4", "1"]);
}

#[test]
fn rolld_is_the_old_nrot() {
    assert_eq!(eval("1 2 3 4 4 rolld"), ["4", "1", "2", "3"]);
    assert_eq!(eval("7 1 2 3 4 4 rolld"), ["7", "4", "1", "2", "3"]);
    assert_eq!(eval("1 2 3 3 rolld"), eval("1 2 3 -rot"));
    assert_eq!(eval("1 2 3 4 4 roll 4 rolld"), ["1", "2", "3", "4"]);
}

#[test]
fn roll_rejects_bad_counts() {
    for count in ["0", "-1", "2.5"] {
        assert_eq!(
            err(&format!("1 2 3 {count} roll")),
            Error::InvalidArgument {
                word: "roll",
                reason: "count must be a positive integer"
            },
            "{count}"
        );
    }
    assert_eq!(
        err("1 2 3 4 rolld"),
        Error::StackUnderflow {
            word: "rolld",
            required: 4,
            found: 3
        }
    );
    assert!(err("1e300 roll").to_string().starts_with("roll: "));
}

#[test]
fn underflow_names_the_word() {
    assert_eq!(
        err("1 +"),
        Error::StackUnderflow {
            word: "+",
            required: 2,
            found: 1
        }
    );
    assert_eq!(err("1 +").to_string(), "+: needs 2 items, stack has 1");
    assert_eq!(
        err("sum"),
        Error::StackUnderflow {
            word: "sum",
            required: 1,
            found: 0
        }
    );
    assert_eq!(
        err("1 2 rot"),
        Error::StackUnderflow {
            word: "rot",
            required: 3,
            found: 2
        }
    );
    assert!(matches!(
        err("roll"),
        Error::StackUnderflow { word: "roll", .. }
    ));
    assert!(matches!(
        err("dup"),
        Error::StackUnderflow { word: "dup", .. }
    ));
}

#[test]
fn unknown_words() {
    assert_eq!(err("foo"), Error::UnknownWord("foo".into()));
    assert_eq!(err("1 2 nrot"), Error::UnknownWord("nrot".into()));
    assert_eq!(err("nan"), Error::UnknownWord("nan".into()));
    assert_eq!(err("inf"), Error::UnknownWord("inf".into()));
}

#[test]
fn math_errors() {
    assert_eq!(
        err("1 0 /"),
        Error::Math {
            word: "/",
            error: MathError::DivisionByZero
        }
    );
    assert!(matches!(
        err("-4 sqrt"),
        Error::Math {
            word: "sqrt",
            error: MathError::Domain(_)
        }
    ));
    assert!(matches!(err("0 ln"), Error::Math { word: "ln", .. }));
    assert!(matches!(err("-1 ln"), Error::Math { word: "ln", .. }));
    assert!(matches!(err("-8 0.5 pow"), Error::Math { word: "pow", .. }));
    assert!(matches!(err("0 -1 pow"), Error::Math { word: "pow", .. }));
}

#[test]
fn error_mid_line_leaves_everything_unchanged() {
    let mut calc = Calculator::new();
    calc.eval_line("1 2").unwrap();
    assert!(calc.eval_line("3 + 0 / 5 +").is_err());
    assert_eq!(shown(&calc), ["1", "2"]);
    assert!(calc.eval_line("clear foo").is_err());
    assert_eq!(shown(&calc), ["1", "2"]);
}

#[test]
fn commands_work_anywhere_on_a_line() {
    let mut calc = Calculator::new();
    let outcome = calc.eval_line("1 2 + help 4").unwrap();
    assert!(outcome.help);
    assert!(!outcome.exit);
    assert_eq!(shown(&calc), ["3", "4"]);

    let outcome = calc.eval_line("10 exit 20").unwrap();
    assert!(outcome.exit);
    assert_eq!(shown(&calc), ["3", "4", "10"]);

    assert_eq!(eval("1 2 clear 3"), ["3"]);
    assert!(Calculator::new().eval_line("1 2 + QUIT").unwrap().exit);
}

#[test]
fn undo_returns_to_earlier_lines() {
    let mut calc = Calculator::new();
    calc.eval_line("1").unwrap();
    calc.eval_line("2").unwrap();
    calc.eval_line("+").unwrap();
    assert_eq!(shown(&calc), ["3"]);
    calc.eval_line("undo").unwrap();
    assert_eq!(shown(&calc), ["1", "2"]);
    calc.eval_line("undo undo").unwrap();
    assert!(calc.stack().is_empty());
    assert_eq!(calc.eval_line("undo"), Err(Error::NothingToUndo));
}

#[test]
fn undo_skips_lines_that_changed_nothing() {
    let mut calc = Calculator::new();
    calc.eval_line("1").unwrap();
    calc.eval_line("help").unwrap();
    calc.eval_line("").unwrap();
    assert!(calc.eval_line("1 0 /").is_err());
    calc.eval_line("undo").unwrap();
    assert!(calc.stack().is_empty());
}

#[test]
fn empty_and_blank_lines() {
    assert!(eval("").is_empty());
    assert!(eval("  \t ").is_empty());
}
