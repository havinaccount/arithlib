# Errors

`arithlib` reports failures through its public `CalculateError` error type.

The calculation API returns a `Result`, allowing the calling application to decide how an error should be presented or handled.

## Why can an expression fail?

Failures can occur while parsing an expression or while evaluating it.

Examples include:

- Invalid or unsupported expression syntax.
- Unmatched or misplaced parentheses.
- Division by zero.
- Arithmetic overflow during checked operations.

The precise error variants and their names are part of the Rust implementation. Check the public definition of `CalculateError` in the version you are using before matching on individual variants.

## Handle errors with `match`

```rust
use arithlib::calculate;

fn main() {
    match calculate("10 / 0") {
        Ok(value) => println!("Result: {value}"),
        Err(error) => eprintln!("Calculation failed: {error}"),
    }
}
```

This keeps the application in control of error reporting.

## Do not assume input is valid

When expressions come from users, treat errors as an expected outcome. Do not use `unwrap()` as the normal way to process user input.

For example, a command-line calculator can print an error and continue asking for another expression instead of terminating whenever one expression is invalid.

## Error type

The public API (`calculate`) returns:

```text
Result<Value, CalculateError>
```

The successful value is an `Value::Integer` or `Value::Float` containing the number. The error is a `CalculateError`.

For the current implementation and exact error details, consult the source definition of `CalculateError`.
