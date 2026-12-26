# arithlib

`arithlib` is a lightweight Rust library for parsing and evaluating arithmetic expressions.

It provides a small public API for evaluating an expression supplied as a string. The library has no external dependencies.

## Features

- Addition, subtraction, multiplication, and division.
- Remainder (`%`) and exponentiation (`^`).
- Integer (`i64`) and floating-point (`f64`) arithmetic.
- Unary plus and unary minus.
- Parenthesized expressions.
- Standard arithmetic operator precedence.
- Left-associative arithmetic operators and right-associative exponentiation.
- Checked integer arithmetic with overflow detection.
- Floating-point arithmetic with non-finite result detection.
- Support for negative exponents.
- Explicit error handling through `Result` instead of requiring callers to use `unwrap()`.

## Current limitations

Variables, function calls, and other operators are not supported.

See [Syntax](docs/SYNTAX.md) for the supported grammar and [Errors](docs/ERRORS.md) for error-handling guidance.

## Installation

Add the repository as a dependency in your `Cargo.toml`:

```bash
cargo add arithlib
```

## Quick start

```rust
use arithlib::calculate;

fn main() {
    let expression = "1 + 2 * (3 + 4)";

    match calculate(expression) {
        Ok(value) => println!("{expression} = {value}"),
        Err(error) => eprintln!("Could not evaluate expression: {error}"),
    }
}
```

The example evaluates to `15`: multiplication has higher precedence than addition, and the parentheses are evaluated first.

`calculate` returns a `Result`, so callers should handle both successful results and errors. See [Usage](docs/USAGE.md) for more examples.

## Documentation

- [Usage](docs/USAGE.md): calling `calculate` and handling its result.
- [Syntax](docs/SYNTAX.md): supported operators, precedence, and limitations.
- [Errors](docs/ERRORS.md): understanding and handling failures.
- [Contributing](CONTRIBUTING.md): building, testing, and checking changes.

## Development

Run the test suite:

```sh
cargo test
```

Run Clippy:

```sh
cargo clippy --all-targets
```

Check formatting:

```sh
cargo fmt --check
```

## About coding

Most of the code is written by me with some AI helps and fixes, Test cases are written by AI and reviewed by me, All the other parts is by me.

## License

This project is distributed under the MIT license. See the repository's `LICENSE` file for the full license text.
