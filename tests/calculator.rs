use rpn_rs::{Calculator, Error, MathError};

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

#[test]
fn exact_arithmetic() {
    assert_eq!(eval("0.1 0.2 +"), ["0.3"]);
    assert_eq!(eval("1 3 /"), ["1/3"]);
    assert_eq!(eval("1 3 / 3 *"), ["1"]);
    assert_eq!(eval("1 3 / 1 6 / +"), ["0.5"]);
    assert_eq!(eval("2 -2 pow"), ["0.25"]);
    assert_eq!(eval("2 100 pow"), ["1267650600228229401496703205376"]);
    assert_eq!(eval("4 9 / sqrt"), ["2/3"]);
    let mut calc = Calculator::new();
    calc.eval_line("1 3 /").unwrap();
    assert!(calc.stack()[0].is_exact());
}

#[test]
fn constants_to_fifty_digits() {
    assert_eq!(
        eval("2 sqrt"),
        ["1.4142135623730950488016887242096980785696718753769"]
    );
    // e = 2.71828182845904523536028747135266249775724709369995...
    assert_eq!(
        eval("1 exp"),
        ["2.7182818284590452353602874713526624977572470937"]
    );
    assert_eq!(
        eval("2 ln"),
        ["0.69314718055994530941723212145817656807550013436026"]
    );
}

#[test]
fn approximate_values_are_contagious() {
    let mut calc = Calculator::new();
    calc.eval_line("1 3 / approx 3 *").unwrap();
    assert!(!calc.stack()[0].is_exact());
    assert_eq!(shown(&calc), ["1"]);
    assert_eq!(eval("10 3 / approx 3 *"), ["10"]);
    assert_eq!(eval("2 sqrt dup * 2 -"), ["0"]);
}

#[test]
fn precision() {
    let mut calc = Calculator::new();
    assert_eq!(calc.precision(), 50);
    calc.eval_line("10 prec 2 sqrt").unwrap();
    assert_eq!(calc.precision(), 10);
    assert_eq!(shown(&calc), ["1.414213562"]);
    for bad in ["0 prec", "1001 prec", "2.5 prec", "-3 prec"] {
        assert!(
            matches!(
                Calculator::new().eval_line(bad),
                Err(Error::InvalidArgument { word: "prec", .. })
            ),
            "{bad}"
        );
    }
    calc.eval_line("undo").unwrap();
    assert_eq!(calc.precision(), 50);
}

#[test]
fn errors_instead_of_non_finite_values() {
    let mut calc = Calculator::new();
    calc.eval_line("5").unwrap();
    for line in [
        "1 0 /",
        "-1 sqrt",
        "0 ln",
        "0 -1 pow",
        "1e30 exp",
        "-8 0.5 pow",
    ] {
        assert!(calc.eval_line(line).is_err(), "{line}");
        assert_eq!(shown(&calc), ["5"], "{line}");
    }
}

#[test]
fn huge_values() {
    assert_eq!(eval("1e400"), ["1e400"]);
    assert_eq!(eval("1e-400 1e-400 +"), ["2e-400"]);
    let r = eval("9 9 9 pow pow");
    assert!(r[0].starts_with("4.28124773175747048036987115930563521339055482241"));
    assert!(r[0].ends_with("e369693099"));
}

#[test]
fn variables_store_and_recall() {
    let mut calc = Calculator::new();
    calc.eval_line("2 sqrt =r 1 2").unwrap();
    assert_eq!(shown(&calc), ["1", "2"]);
    calc.eval_line("clear r r *").unwrap();
    assert_eq!(shown(&calc), ["2"]);
    calc.eval_line("=two_2 two_2 two_2 +").unwrap();
    assert_eq!(shown(&calc), ["4"]);
    let vars: Vec<_> = calc.variables().map(|(k, v)| format!("{k}={v}")).collect();
    assert_eq!(
        vars,
        [
            "r=1.4142135623730950488016887242096980785696718753769",
            "two_2=2"
        ]
    );
    // Overwrite; names are case-sensitive.
    calc.eval_line("7 =r 8 =R r R").unwrap();
    assert_eq!(shown(&calc), ["4", "7", "8"]);
}

#[test]
fn variable_errors() {
    assert_eq!(err("x"), Error::UnknownWord("x".into()));
    assert_eq!(err("1 =sqrt"), Error::ReservedName("sqrt".into()));
    assert_eq!(err("1 =SQRT"), Error::ReservedName("SQRT".into()));
    assert_eq!(err("1 =quit"), Error::ReservedName("quit".into()));
    assert_eq!(err("1 ="), Error::InvalidName("=".into()));
    assert_eq!(err("1 =2x"), Error::InvalidName("=2x".into()));
    assert_eq!(err("1 =a-b"), Error::InvalidName("=a-b".into()));
    assert!(matches!(err("=x"), Error::StackUnderflow { word: "=", .. }));
}

#[test]
fn variables_are_part_of_the_transaction() {
    let mut calc = Calculator::new();
    calc.eval_line("1 =x").unwrap();
    assert!(calc.eval_line("2 =x 1 0 /").is_err());
    calc.eval_line("x").unwrap();
    assert_eq!(shown(&calc), ["1"]);
    calc.eval_line("5 =x").unwrap();
    calc.eval_line("undo").unwrap();
    calc.eval_line("clear x").unwrap();
    assert_eq!(shown(&calc), ["1"]);
}

#[test]
fn vars_word_sets_the_outcome() {
    let mut calc = Calculator::new();
    let outcome = calc.eval_line("1 =a vars").unwrap();
    assert!(outcome.variables);
    assert!(!outcome.help);
}
