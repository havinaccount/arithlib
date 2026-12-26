# Expression Syntax

`arithlib` currently supports a deliberately limited arithmetic expression language.

## Supported Operators

| Operator | Operation      | Precedence |
|----------|----------------|-----------:|
| `+`      | Addition       |          1 |
| `-`      | Subtraction    |          1 |
| `*`      | Multiplication |          2 |
| `/`      | Division       |          2 |
| `%`      | Remainder      |          2 |
| `^`      | Exponentiation |          3 |

A higher precedence means that the operator is evaluated before operators with lower precedence.

Unary plus and unary minus are also supported.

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

## Unary Operators

The language supports unary plus and unary minus.

| Operator | Operation      |
|----------|----------------|
| `+`      | Unary plus     |
| `-`      | Unary negation |

Unary plus preserves the operand's value and type.

Unary negation preserves the numeric type, provided the operation does not overflow.

Unary operators have lower precedence than exponentiation. For example:

```text
-2 ^ 2
```

is interpreted as:

```text
-(2 ^ 2)
```

Parentheses can be used to change this grouping:

```text
(-2) ^ 2
```

## Associativity

Addition, subtraction, multiplication, division, and remainder are left-associative.

For example:

```text
20 / 5 / 2
```

is grouped as:

```text
(20 / 5) / 2
```

It evaluates to `2.0`.

Exponentiation is right-associative.

For example:

```text
2 ^ 3 ^ 2
```

is grouped as:

```text
2 ^ (3 ^ 2)
```

It evaluates to `512`.

## Number Arithmetic

`arithlib` supports two numeric types:

- Integers, represented by signed 64-bit integers (`i64`).
- Floating-point numbers, represented by 64-bit floating-point values (`f64`).

Integer-only addition, subtraction, and multiplication preserve integer results. These operations use checked arithmetic and report overflow instead of silently wrapping.

Integer exponentiation with a nonnegative integer exponent also preserves integer results, provided the operation does not overflow.

Division always produces a floating-point result, including exact divisions.

Remainder preserves integer results when both operands are integers. Operations involving floating-point operands produce floating-point results.

Exponentiation with a negative integer exponent produces a floating-point result. Floating-point exponentiation also produces a floating-point result.

Mixed integer and floating-point operations produce floating-point results. Converting an integer to `f64` can lose precision for values outside the exact integer range of `f64` (approximately -2^53 to 2^53).

Floating-point arithmetic can introduce rounding errors. Non-finite results (infinity and NaN) are rejected as overflow errors.

Division and remainder by zero are reported as evaluation errors.

## Numeric Precision

Integer arithmetic uses checked operations to detect overflow.

When an integer participates in floating-point arithmetic, it is converted to `f64`. Since `f64` cannot represent every 64-bit integer exactly, integers outside the exact precision range (approximately -2^53 to 2^53) may lose precision.

Floating-point arithmetic may also introduce rounding errors. Results that are not finite (infinity or NaN) are rejected as overflow errors.

## Unsupported Syntax

The current implementation does not support:

- Variables or named constants.
- Function calls.
- Implicit multiplication.

These are limitations of the current expression language, not syntax that users should assume will work.

## Example Expressions

| Expression    | Result |
|---------------|-------:|
| `1 + 2`       |    `3` |
| `(2 + 3) * 4` |   `20` |
| `20 / 5 / 2`  |  `2.0` |
| `18 - 6 / 2`  | `15.0` |
| `2 + 3 * 4`   |   `14` |
| `-5 + 2`      |   `-3` |
| `10 % 3`      |    `1` |
| `2 ^ 3`       |    `8` |
| `2 ^ 3 ^ 2`   |  `512` |
| `2 ^ -2`      | `0.25` |

Use `calculate` to evaluate an expression and handle its returned `Result`. See [Usage](crate::docs::Usage).
