# Usage

This guide explains how to use `arithlib` from another Rust project.

## Add the dependency

In your terminal:

```bash
cargo add arithlib
```

Then import the public function:

```rust
use arithlib::calculate;
```

## Evaluate an expression

The main entry point is `calculate`.

```rust
use arithlib::calculate;

fn main() {
    let result = calculate("10 + 5 * 2");

    match result {
        Ok(value) => println!("Result: {value}"),
        Err(error) => eprintln!("Calculation failed: {error}"),
    }
}
```

The expression evaluates to `20.0`, because multiplication has higher precedence than addition.

## Handle errors

`calculate` returns a `Result`. A successful calculation contains the resulting number. If parsing or evaluation fails, the function returns an error instead.

For a simple application, matching on the result is often the clearest approach:

```rust
use arithlib::calculate;

fn main() {
    let input = "(8 + 4) / 3";

    match calculate(input) {
        Ok(value) => println!("{value}"),
        Err(error) => eprintln!("Invalid expression: {error}"),
    }
}
```

Avoid calling `Result::unwrap()` on expressions that come from user input. Invalid input and arithmetic errors are normal conditions that an application should handle.

For more information, see [Errors](crate::docs::Errors).

## Evaluate user-provided input

If an application accepts expressions from a user, pass the input string to `calculate` and handle the returned `Result`.

The library evaluates the expression. Reading input, displaying prompts, and deciding how to present errors are responsibilities of the application using `arithlib`.

## Public API

The main calculation entry point is:

<!-- Avoid changing signatures to `'```rust'` since it would make cargo flag it -->

```text
pub fn calculate(expression: &str) -> Result<Value, CalculateError>
```

`CalculateError` is the error type returned by the public calculation API. The exact error variants should be checked against the version of the crate being used.
