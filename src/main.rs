//! The `rpn` command: interactive, one-shot and piped front ends for
//! [`rpn_rs::Calculator`].

use rpn_rs::{Calculator, Number, Outcome};
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: rpn                 interactive calculator
       rpn EXPRESSION...   evaluate the arguments as one line, print the stack
       ... | rpn           evaluate each input line, print the final stack

Quote words the shell would expand: rpn '2 3 *'

Options:
  -h, --help     print this help and the list of words
  -V, --version  print the version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            print!("{USAGE}\n{}", rpn_rs::help_text());
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("rpn {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(_) => one_shot(&args.join(" ")),
        None if io::stdin().is_terminal() => report(repl()),
        None => report(batch()),
    }
}

fn report(result: io::Result<ExitCode>) -> ExitCode {
    result.unwrap_or_else(|e| {
        eprintln!("rpn: {e}");
        ExitCode::FAILURE
    })
}

/// `rpn 1 2 +`: one line from the arguments.
fn one_shot(line: &str) -> ExitCode {
    let mut calc = Calculator::new();
    match calc.eval_line(line) {
        Ok(outcome) => {
            show(&calc, outcome);
            print_plain(calc.stack());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("rpn: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Piped input: every line in turn, errors to stderr, final stack to stdout.
fn batch() -> io::Result<ExitCode> {
    let mut calc = Calculator::new();
    let mut status = ExitCode::SUCCESS;
    for (number, line) in io::stdin().lock().lines().enumerate() {
        match calc.eval_line(&line?) {
            Ok(outcome) => {
                show(&calc, outcome);
                if outcome.exit {
                    break;
                }
            }
            Err(e) => {
                eprintln!("rpn: line {}: {e}", number + 1);
                status = ExitCode::FAILURE;
            }
        }
    }
    print_plain(calc.stack());
    Ok(status)
}

fn repl() -> io::Result<ExitCode> {
    let mut calc = Calculator::new();
    let stdin = io::stdin();
    println!(
        "rpn {}: type help for the list of words, exit or Ctrl-D to leave",
        env!("CARGO_PKG_VERSION")
    );
    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            println!();
            return Ok(ExitCode::SUCCESS);
        }
        match calc.eval_line(&line) {
            Ok(outcome) => {
                show(&calc, outcome);
                if outcome.exit {
                    return Ok(ExitCode::SUCCESS);
                }
            }
            Err(e) => eprintln!("Error: {e}"),
        }
        print_levels(calc.stack());
    }
}

/// Prints what a line asked for with `help` or `vars`.
fn show(calc: &Calculator, outcome: Outcome) {
    if outcome.help {
        print!("{}", rpn_rs::help_text());
    }
    if outcome.variables {
        let mut any = false;
        for (name, value) in calc.variables() {
            println!("{name} = {value}");
            any = true;
        }
        if !any {
            println!("(no variables)");
        }
    }
}

/// One item per line, bottom first, for scripts.
fn print_plain(stack: &[Number]) {
    for x in stack {
        println!("{x}");
    }
}

/// Numbered levels, top item last as level 1, as on HP calculators.
fn print_levels(stack: &[Number]) {
    let width = stack.len().to_string().len();
    for (i, x) in stack.iter().enumerate() {
        println!("{:>width$}: {x}", stack.len() - i);
    }
}
