use rpn::{CalculatorError, RpnCalculator, Token};
use std::io::{self, Write};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn print_help() {
    println!("\nAvailable operators:");
    println!("  Basic arithmetic: +, -, *, /");
    println!("  Power operations: pow (or ^), sqrt, exp, ln");
    println!("  Stack manipulation: swap, drop, dup, rot, nrot, sum");
    println!("  Other commands: help (or ?), clear, exit (or quit)");
    println!("\nExamples:");
    println!("  5 3 +        → 8");
    println!("  10 2 /       → 5");
    println!("  2 3 pow      → 8");
    println!("  16 sqrt      → 4");
    println!("  1 2 3 rot    → [3, 1, 2]");
    println!("  1 2 3 4 4 nrot → [4, 1, 2, 3]");
    println!();
}

fn run() -> io::Result<()> {
    let mut calculator = RpnCalculator::new();

    println!("RPN Calculator");
    print_help();

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            println!("Goodbye!");
            break;
        }

        if input.eq_ignore_ascii_case("clear") {
            calculator.clear();
            println!("Stack cleared");
            continue;
        }

        if input.is_empty() {
            continue;
        }

        for token_str in input.split_whitespace() {
            match token_str.parse::<Token>() {
                Ok(Token::Number(num)) => {
                    calculator.push(num);
                }
                Ok(Token::Operator(op)) => {
                    match calculator.apply_operator(op) {
                        Err(CalculatorError::HelpRequested) => {
                            print_help();
                            continue;
                        }
                        Err(e) => {
                            eprintln!("Error: {e}");
                        }
                        Ok(()) => {}
                    }
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                }
            }
        }

        print!("Stack: [");
        for (i, &value) in calculator.stack().iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!("{value}");
        }
        println!("]")
    }

    Ok(())
}
