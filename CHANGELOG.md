# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/) (0.y: a minor bump may break).

## [Unreleased]

## [0.1.1] - 2026-12-08

### Added

- Line editing in the interactive mode (rustyline): cursor movement, Up/Down
  through earlier lines, Ctrl-R search, Ctrl-C discards the current line.
- History kept between sessions in `$XDG_STATE_HOME/rpn/history` (default
  `~/.local/state/rpn/history`), 1,000 lines, duplicates and lines starting
  with a space skipped; `RPN_HISTORY` sets another file, empty disables it.
- Default feature `cli` for the binary and its line editor; library users can
  turn it off with `default-features = false`.

## [0.1.0] - 2026-12-08

First release on crates.io, as `rpn-rs`; the installed command is `rpn`.
The repository moved from sourcehut (`~danprobst/rpn`) to GitHub with its
history.

### Added

- Exact numbers: literals are rationals, so `0.1 0.2 +` is `0.3` and
  `1 3 /` stays `1/3`; `+ - * /` and integer powers keep them exact.
- Approximate numbers with arbitrary precision for `sqrt`, `exp`, `ln` and
  fractional powers: 50 significant digits by default, `n prec` sets 1 to
  1000; `approx` converts the top item.
- Variables: `=x` moves the top item into `x`, a bare `x` pushes it again,
  `vars` lists them.
- `undo` returns to the state before the previous line (up to 100 lines).
- `-rot`, `roll` and `rolld` (HP style: `n` counts the items involved).
- One-shot mode (`rpn 2 3 +`), piped input (final stack on stdout, errors
  with line numbers on stderr, exit status 1 on any error), `--help`,
  `--version`.
- Library API: `Calculator::eval_line` with no I/O, `Outcome`, `Number`,
  `Error`, `MathError`, `help_text`.

### Changed

- `rot` follows Forth: `a b c -- b c a`. The old behaviour is `-rot`.
- `help`, `clear`, `exit` and `quit` are words and work anywhere on a line;
  all words are case-insensitive.
- The interactive stack display shows numbered levels, level 1 on top.

### Removed

- `nrot`; use `rolld`, which does the same.

### Fixed

- Piped input and Ctrl-D no longer loop forever at end of input.
- A line with an error is rejected as a whole; before, the tokens up to the
  error had already changed the stack.
- Unknown words are reported as such, not as invalid numbers.
- `nan`, `inf`, division by zero, `0 ln`, `0 -1 pow`, overflow and fractional
  powers of negative numbers are errors; no non-finite value reaches the stack.
- Stack underflow errors name the word that failed.

[Unreleased]: https://github.com/theHausdorffMetric/rpn-rs/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/theHausdorffMetric/rpn-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/theHausdorffMetric/rpn-rs/releases/tag/v0.1.0
