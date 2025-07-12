# RPN Calculator

A command-line Reverse Polish Notation (RPN) calculator written in Rust.

## Overview

This calculator uses postfix notation where operators come after their operands. For example, to calculate 5 + 3, you would enter `5 3 +`.

## Features

### Arithmetic Operations
- **Addition** (`+`): Adds two numbers
- **Subtraction** (`-`): Subtracts the second number from the first
- **Multiplication** (`*`): Multiplies two numbers
- **Division** (`/`): Divides the first number by the second
- **Power** (`pow` or `^`): Raises the first number to the power of the second

### Mathematical Functions
- **Square Root** (`sqrt`): Calculates the square root of a number
- **Exponential** (`exp`): Calculates e^x
- **Natural Logarithm** (`ln`): Calculates the natural logarithm

### Stack Operations
- **Swap** (`swap`): Swaps the top two values on the stack
- **Drop** (`drop`): Removes the top value from the stack
- **Sum** (`sum`): Adds all values on the stack and replaces them with the result

### Commands
- **Help** (`help` or `?`): Displays available operators
- **Clear** (`clear`): Clears the entire stack
- **Exit** (`exit` or `quit`): Exits the calculator

## Usage

Run the calculator:
```bash
cargo run
```

### Examples

```
> 5 3 +
Stack: [8]

> 10 2 /
Stack: [8, 5]

> 2 3 pow
Stack: [8, 5, 8]

> sum
Stack: [21]

> 16 sqrt
Stack: [21, 4]

> clear
Stack cleared
Stack: []
```

### Complex Calculations

Calculate (5 + 3) × 2 - 1:
```
> 5 3 +
Stack: [8]
> 2 *
Stack: [16]
> 1 -
Stack: [15]
```

## Building

```bash
cargo build --release
```

## Testing

```bash
cargo test
```

## License

This project is licensed under the GNU General Public License v3.0 - see the LICENSE file for details.