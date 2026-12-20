# Expression syntax

`arithlib` currently supports a deliberately limited arithmetic expression language.

## Supported operators

| Operator | Operation      | Precedence |
|----------|----------------|-----------:|
| `+`      | Addition       |          1 |
| `-`      | Subtraction    |          1 |
| `*`      | Multiplication |          2 |
| `/`      | Division       |          2 |

A higher precedence means that the operator is evaluated before operators with lower precedence.

## Parentheses

Parentheses can be used to group expressions and override the normal precedence rules.

```text
1 + 2 * 3
```

Multiplication is evaluated first, producing `7`.

```text
(1 + 2) * 3
```

The parenthesized addition is evaluated first, producing `9`.

## Unary operators

The language supports unary plus and unary minus.

| Operator | Operation      |
|----------|----------------|
| `+`      | Unary plus     |
| `-`      | Unary negation |

Unary plus preserves the operand's value and type.

Unary negation preserves the numeric type, provided the operation does
not overflow.

## Associativity

Binary operators are left-associative.

For example:

```text
20 / 5 / 2
```

is grouped as:

```text
(20 / 5) / 2
```

It evaluates to `2.0`.

## Number arithmetic

`arithlib` supports two numeric types:

- Integers, represented by signed 64-bit integers (`i64`).
- Floating-point numbers, represented by 64-bit floating-point values (`f64`).

Integer-only addition, subtraction, and multiplication preserve integer
results. These operations use checked arithmetic and report overflow
instead of silently wrapping.

Division always produces a floating-point result, including exact divisions.

Mixed integer and floating-point operations produce floating-point results.
Converting an integer to `f64` can lose precision for values outside the
exact integer range of `f64` (approximately -2^53 to 2^53).

Floating-point arithmetic can introduce rounding errors. Non-finite results
(infinity and NaN) are rejected as overflow errors.

Division by zero is reported as an evaluation error.

### Numeric Precision

All numeric values are evaluated as `f64`.

Integer literals are converted to `f64` during evaluation. Since `f64` cannot
represent every 64-bit integer exactly, integer literals exceeding the exact
integer precision limit (2^53) may lose precision.

Floating-point arithmetic may also introduce rounding errors. Results that
are not finite (infinity or NaN) are rejected as overflow errors.

## Unsupported syntax

The current implementation does not support:

- Variables or named constants.
- Function calls.
- Exponentiation.
- Modulo.
- Implicit multiplication.

These are limitations of the current expression language, not syntax that users should assume will work.

## Example expressions

The following expressions use supported syntax:

| Expression    | Result |
|---------------|-------:|
| `1 + 2`       |    `3` |
| `(2 + 3) * 4` |   `20` |
| `20 / 5 / 2`  |  `2.0` |
| `18 - 6 / 2`  | `15.0` |
| `2 + 3 * 4`   |   `14` |
| `-5 + 2`      |   `-3` |

Use `calculate` to evaluate an expression and handle its returned `Result`. See [Usage](crate::docs::Usage).
