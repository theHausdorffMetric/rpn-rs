# rpn-rs

A command-line Reverse Polish Notation calculator with exact fractions and
arbitrary-precision decimals. The command is `rpn`.

```
$ rpn '0.1 0.2 +'
0.3
$ rpn '1 3 / 1 6 / +'
0.5
$ rpn '2 sqrt'
1.4142135623730950488016887242096980785696718753769
```

## Install

```bash
cargo install rpn-rs
```

## Usage

```
rpn                 interactive calculator
rpn EXPRESSION...   evaluate the arguments as one line, print the stack
... | rpn           evaluate each input line, print the final stack
```

Quote words the shell would expand, such as `*`: `rpn '2 3 *'`.

The interactive mode has line editing: Left and Right move the cursor, Up and
Down step through earlier lines, Ctrl-R searches them, Ctrl-C discards the line
being typed and Ctrl-D leaves. History is kept between sessions in
`$XDG_STATE_HOME/rpn/history` (default `~/.local/state/rpn/history`, up to
1,000 lines); set `RPN_HISTORY` to use another file, or to an empty value to
keep none. Lines starting with a space are not recorded.

Numbers and words are separated by spaces. Words come after the numbers
they act on: `5 3 +` is 8, `5 3 + 2 *` is 16. A line runs as a whole: if any
word on it fails, the error is shown and the stack, the variables and the
precision stay as they were.

In interactive mode the stack is shown after every line, as numbered levels
with the top item as level 1:

```
> 1 2 3
3: 1
2: 2
1: 3
> rot
3: 2
2: 3
1: 1
```

With piped input, `rpn` prints the final stack, one item per line, bottom
first. Errors go to standard error with their line number, and the exit
status is 1 if any line failed.

## Numbers

Numbers are **exact** as long as possible. Every literal, including `0.1`,
is an exact fraction, and `+ - * /` and integer powers keep it exact:

```
> 1 3 /
1: 1/3
> 3 *
1: 1
```

Exact values print as integers or decimals when they have a finite decimal
expansion, and as fractions (`1/3`) otherwise.

`sqrt`, `exp`, `ln` and fractional powers give **approximate** values with 50
significant digits. `n prec` changes that (1 to 1000), and `approx` turns the
top item into an approximate value. Once an operand is approximate, so is
the result. `sqrt` of a perfect square such as `4 9 /` stays exact (`2/3`).

Literals may use an exponent (`1.5e-3`). Very large and very small values are
shown in scientific notation. Exact values that would grow beyond about 1,230
digits become approximate, so `9 9 9 pow pow` answers at once.

Division by zero, roots and logarithms of negative numbers, and results too
large to represent are errors. `nan` and `inf` are not numbers.

## Words

Words are case-insensitive. `help` lists them all.

| Word | Stack effect | Action |
|---|---|---|
| `+` `-` `*` `/` | `a b -- r` | arithmetic |
| `pow`, `^` | `a b -- a^b` | power |
| `sum` | `x1 .. xn -- sum` | add up the whole stack |
| `sqrt` `exp` `ln` | `x -- r` | square root, exponential, natural logarithm |
| `dup` | `a -- a a` | duplicate the top item |
| `drop` | `a --` | remove the top item |
| `swap` | `a b -- b a` | exchange the top two items |
| `rot` | `a b c -- b c a` | move the third item to the top (as in Forth) |
| `-rot` | `a b c -- c a b` | move the top item to third place |
| `roll` | `x1 .. xn n -- x2 .. xn x1` | move the n-th item to the top |
| `rolld` | `x1 .. xn n -- xn x1 .. xn-1` | move the top item down to the n-th place |
| `clear` | `x1 .. xn --` | empty the stack |
| `approx` | `x -- x` | make the top item approximate |
| `prec` | `n --` | set the digits of approximate results |
| `vars` | | list the variables |
| `undo` | | return to the state before the previous line |
| `help`, `?` | | show the list of words |
| `exit`, `quit` | | leave the calculator |

`roll` and `rolld` count as HP calculators do: `n` is the number of items
involved, so `3 roll` is `rot`, `2 roll` is `swap` and `3 rolld` is `-rot`.

```
> 1 2 3 4 4 roll
4: 2
3: 3
2: 4
1: 1
```

## Variables

`=x` moves the top item into the variable `x`; a bare `x` pushes its value
again. Names start with a letter or `_` and continue with letters, digits or
`_`; they are case-sensitive and cannot be the name of a word.

```
> 2 sqrt =r
> r r *
1: 2
```

## Library

The calculator is also a library: `rpn_rs::Calculator::eval_line` evaluates
a line without any I/O. To use it without the command-line front end and its
line-editor dependency, turn off the default `cli` feature:
`rpn-rs = { version = "0.1", default-features = false }`. See the [API documentation](https://docs.rs/rpn-rs).

## Building

```bash
cargo build --release
just gate   # fmt, clippy, tests, docs, cargo audit, publish dry run
```

## License

GPL-3.0-or-later; see [LICENSE](LICENSE).
