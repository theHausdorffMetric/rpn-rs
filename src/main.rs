//! The `rpn` command: interactive, one-shot and piped front ends for
//! [`rpn_rs::Calculator`].

use rpn_rs::{Calculator, Number, Outcome};
use rustyline::error::ReadlineError;
use rustyline::{Config, DefaultEditor};
use std::io::{self, BufRead, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: rpn                 interactive calculator
       rpn EXPRESSION...   evaluate the arguments as one line, print the stack
       ... | rpn           evaluate each input line, print the final stack

Quote words the shell would expand: rpn '2 3 *'

Interactive mode has line editing; Up and Down step through earlier lines,
Ctrl-R searches them. History is kept in $XDG_STATE_HOME/rpn/history
(default ~/.local/state/rpn/history); set RPN_HISTORY to another file, or to
nothing to keep no history.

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

/// Interactive mode: line editing and history from rustyline.
fn repl() -> io::Result<ExitCode> {
    let config = Config::builder()
        .max_history_size(HISTORY_SIZE)
        .map_err(io::Error::other)?
        .history_ignore_dups(true)
        .map_err(io::Error::other)?
        .history_ignore_space(true)
        .build();
    let mut editor = DefaultEditor::with_config(config).map_err(io::Error::other)?;
    let history = history_path();
    if let Some(path) = history.as_deref().filter(|p| p.exists())
        && let Err(e) = editor.load_history(path)
    {
        eprintln!("rpn: cannot read history {}: {e}", path.display());
    }

    let mut calc = Calculator::new();
    println!(
        "rpn {}: type help for the list of words, exit or Ctrl-D to leave",
        env!("CARGO_PKG_VERSION")
    );
    loop {
        let line = match editor.readline("> ") {
            Ok(line) => line,
            // Ctrl-C discards the line being typed.
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => return Ok(ExitCode::SUCCESS),
            Err(e) => return Err(io::Error::other(e)),
        };
        if !line.trim().is_empty()
            && editor.add_history_entry(line.as_str()).unwrap_or(false)
            && let Some(path) = &history
        {
            save_history(&mut editor, path);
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

/// Entries kept in the history file.
const HISTORY_SIZE: usize = 1000;

/// `$RPN_HISTORY` if set (empty: no history file), else
/// `$XDG_STATE_HOME/rpn/history`, else `~/.local/state/rpn/history`.
fn history_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RPN_HISTORY") {
        return (!path.is_empty()).then(|| PathBuf::from(path));
    }
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|h| h.join(".local/state")))?;
    Some(state.join("rpn/history"))
}

/// Appends the new entry to the history file, so a killed session loses
/// nothing and parallel sessions do not overwrite each other.
fn save_history(editor: &mut DefaultEditor, path: &Path) {
    let result = match path.parent() {
        Some(dir) => std::fs::create_dir_all(dir).map_err(ReadlineError::from),
        None => Ok(()),
    }
    .and_then(|()| editor.append_history(path));
    if let Err(e) = result {
        eprintln!("rpn: cannot write history {}: {e}", path.display());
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
