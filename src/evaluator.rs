/// Custom error types for Evaluation Errors
#[derive(Debug, PartialEq, Eq)]
pub enum EvaluationError {
    /// Division on zero after evaluation
    DivisionByZero,
    /// The result is bigger than [`i64`] limits
    Overflow,
}

/// Represents the result of evaluating an arithmetic expression.
///
/// Values retain their numeric type where possible:
///
/// - [`Value::Integer`] represents a signed 64-bit integer.
/// - [`Value::Float`] represents a 64-bit floating-point number.
///
/// Integer addition, subtraction, and multiplication preserve the
/// integer type when the result fits within the [`i64`] range.
/// Division always produces a floating-point result. Operations
/// involving at least one floating-point operand also produce
/// floating-point results.
///
/// # Examples
///
/// ```rust
/// use arithlib::Value;
///
/// # fn main() {
/// let integer = Value::Integer(42);
/// let float = Value::Float(3.14);
///
/// assert_eq!(integer, Value::Integer(42));
/// assert_eq!(float, Value::Float(3.14));
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A signed 64-bit integer.
    Integer(i64),

    /// A 64-bit floating point number.
    Float(f64),
}

use crate::{BinaryOp, Expr, parser::UnaryOp};

/// Evaluates an AST and returns its numeric result.
///
/// The AST is assumed to be well-formed. This function does not validate
/// structure beyond what the type system enforces — malformed [`Expr`] values
/// constructed by hand rather than by [`crate::parser::parse`] may produce surprising
/// results.
///
/// # Errors
///
/// Returns [`EvaluationError::Overflow`] if an integer operation
/// overflows or a floating-point operation produces a non-finite result.
/// [`EvaluationError::DivisionByZero`] if a division has a zero divisor.
///
/// # Examples
///
/// Evaluating a valid AST:
///
/// ```
/// use arithlib::{parse, tokenize, evaluate, Value};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let ast = parse(tokenize("1 + 2 * (3 + 4)")?)?;
/// assert_eq!(evaluate(&ast)?, Value::Integer(15));
/// # Ok(())
/// # }
/// ```
pub fn evaluate(expr: &Expr) -> Result<Value, EvaluationError> {
    match expr {
        Expr::Number(n) => Ok(Value::Integer(*n)),
        Expr::FloatingPoint(n) => Ok(Value::Float(validate_result(*n)?)),
        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let lhs = evaluate(left)?;
            let rhs = evaluate(right)?;
            evaluate_binary(*operator, lhs, rhs)
        }
        Expr::Unary { operator, operand } => {
            let value = evaluate(operand)?;

            match (operator, value) {
                (UnaryOp::Plus, value) => Ok(value),

                (UnaryOp::Negate, Value::Integer(n)) => n
                    .checked_neg()
                    .map(Value::Integer)
                    .ok_or(EvaluationError::Overflow),

                (UnaryOp::Negate, Value::Float(n)) => validate_result(-n).map(Value::Float),
            }
        }
    }
}

fn validate_result(value: f64) -> Result<f64, EvaluationError> {
    if !value.is_finite() {
        // Return overflow if the current number is not finite
        // Normally occurs when overflow, NaN or a infinite number gets supplied
        return Err(EvaluationError::Overflow);
    }

    Ok(value)
}

#[allow(clippy::cast_precision_loss)] // Division and Remainder is turned into the real version, so precision loss would likely happen
fn evaluate_binary(operator: BinaryOp, lhs: Value, rhs: Value) -> Result<Value, EvaluationError> {
    // Code duplication in a good way :>
    // [`Option::map`] => turns this shit [`i64`] or [`f64`] into [`Value::Integer(i64)`] or [`Value::Float(f64)`]
    match (lhs, rhs) {
        (Value::Integer(a), Value::Integer(b)) => match operator {
            BinaryOp::Add => a
                .checked_add(b)
                .map(Value::Integer)
                .ok_or(EvaluationError::Overflow),
            BinaryOp::Sub => a
                .checked_sub(b)
                .map(Value::Integer)
                .ok_or(EvaluationError::Overflow),
            BinaryOp::Mul => a
                .checked_mul(b)
                .map(Value::Integer)
                .ok_or(EvaluationError::Overflow),
            BinaryOp::Div => {
                if b == 0 {
                    return Err(EvaluationError::DivisionByZero);
                }

                validate_result(a as f64 / b as f64).map(Value::Float)
            }
            BinaryOp::Exp => {
                if b >= 0 {
                    let exponent = u32::try_from(b).map_err(|_| EvaluationError::Overflow)?;

                    a.checked_pow(exponent)
                        .map(Value::Integer)
                        .ok_or(EvaluationError::Overflow)
                } else {
                    validate_result((a as f64).powf(b as f64)).map(Value::Float)
                }
            }
            BinaryOp::Mod => {
                if b == 0 {
                    return Err(EvaluationError::DivisionByZero);
                }

                a.checked_rem(b)
                    .map(Value::Integer)
                    .ok_or(EvaluationError::Overflow)
            }
        },
        (Value::Float(a), Value::Float(b)) => match operator {
            BinaryOp::Add => validate_result(a + b).map(Value::Float),
            BinaryOp::Sub => validate_result(a - b).map(Value::Float),
            BinaryOp::Mul => validate_result(a * b).map(Value::Float),
            BinaryOp::Div => {
                if b == 0.0 {
                    return Err(EvaluationError::DivisionByZero);
                }

                validate_result(a / b).map(Value::Float)
            }
            BinaryOp::Exp => validate_result(a.powf(b)).map(Value::Float),
            BinaryOp::Mod => {
                if b == 0.0 {
                    return Err(EvaluationError::DivisionByZero);
                }

                validate_result(a % b).map(Value::Float)
            }
        },

        (Value::Integer(a), Value::Float(b)) => {
            let a = a as f64;
            match operator {
                BinaryOp::Add => validate_result(a + b).map(Value::Float),
                BinaryOp::Sub => validate_result(a - b).map(Value::Float),
                BinaryOp::Mul => validate_result(a * b).map(Value::Float),
                BinaryOp::Div => {
                    if b == 0.0 {
                        return Err(EvaluationError::DivisionByZero);
                    }

                    validate_result(a / b).map(Value::Float)
                }
                BinaryOp::Exp => validate_result(a.powf(b)).map(Value::Float),
                BinaryOp::Mod => {
                    if b == 0.0 {
                        return Err(EvaluationError::DivisionByZero);
                    }

                    validate_result(a % b).map(Value::Float)
                }
            }
        }

        (Value::Float(a), Value::Integer(b)) => {
            let b = b as f64;
            match operator {
                BinaryOp::Add => validate_result(a + b).map(Value::Float),
                BinaryOp::Sub => validate_result(a - b).map(Value::Float),
                BinaryOp::Mul => validate_result(a * b).map(Value::Float),
                BinaryOp::Div => {
                    if b == 0.0 {
                        return Err(EvaluationError::DivisionByZero);
                    }

                    validate_result(a / b).map(Value::Float)
                }
                BinaryOp::Exp => validate_result(a.powf(b)).map(Value::Float),
                BinaryOp::Mod => {
                    if b == 0.0 {
                        return Err(EvaluationError::DivisionByZero);
                    }

                    validate_result(a % b).map(Value::Float)
                }
            }
        }
    }
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaluationError::Overflow => write!(f, "arithmetic overflow"),
            EvaluationError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

impl std::error::Error for EvaluationError {}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Integer(a) => write!(f, "{a}"),
            Value::Float(a) => write!(f, "{a}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(value: i64) -> Expr {
        Expr::Number(value)
    }

    fn float(value: f64) -> Expr {
        Expr::FloatingPoint(value)
    }

    fn binary(left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn unary(operator: UnaryOp, operand: Expr) -> Expr {
        Expr::Unary {
            operator,
            operand: Box::new(operand),
        }
    }

    // Integer arithmetic

    #[test]
    fn integer_literal() {
        assert_eq!(evaluate(&number(42)).unwrap(), Value::Integer(42));
    }

    #[test]
    fn integer_addition() {
        let expr = binary(number(2), BinaryOp::Add, number(3));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(5));
    }

    #[test]
    fn integer_subtraction() {
        let expr = binary(number(7), BinaryOp::Sub, number(3));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(4));
    }

    #[test]
    fn integer_multiplication() {
        let expr = binary(number(4), BinaryOp::Mul, number(3));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(12));
    }

    #[test]
    fn integer_zero_addition() {
        let expr = binary(number(0), BinaryOp::Add, number(5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(5));
    }

    #[test]
    fn integer_negative_result() {
        let expr = binary(number(3), BinaryOp::Sub, number(8));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(-5));
    }

    #[test]
    fn integer_addition_overflow() {
        let expr = binary(number(i64::MAX), BinaryOp::Add, number(1));
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn integer_subtraction_overflow() {
        let expr = binary(number(i64::MIN), BinaryOp::Sub, number(1));
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn integer_multiplication_overflow() {
        let expr = binary(number(i64::MAX), BinaryOp::Mul, number(2));
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn maximum_integer_addition_without_overflow() {
        let expr = binary(number(i64::MAX - 1), BinaryOp::Add, number(1));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(i64::MAX));
    }

    #[test]
    fn minimum_integer_subtraction_without_overflow() {
        let expr = binary(number(i64::MIN + 1), BinaryOp::Sub, number(1));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(i64::MIN));
    }

    #[test]
    fn minimum_integer_multiplication_by_one() {
        let expr = binary(number(i64::MIN), BinaryOp::Mul, number(1));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(i64::MIN));
    }

    // Floating-point arithmetic

    #[test]
    fn float_literal() {
        assert_eq!(evaluate(&float(42.5)).unwrap(), Value::Float(42.5));
    }

    #[test]
    fn float_addition() {
        let expr = binary(float(1.5), BinaryOp::Add, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(4.0));
    }

    #[test]
    fn float_subtraction() {
        let expr = binary(float(5.5), BinaryOp::Sub, float(2.0));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(3.5));
    }

    #[test]
    fn float_multiplication() {
        let expr = binary(float(2.5), BinaryOp::Mul, float(2.0));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(5.0));
    }

    #[test]
    fn float_division() {
        let expr = binary(float(5.0), BinaryOp::Div, float(2.0));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(2.5));
    }

    #[test]
    fn float_negative_result() {
        let expr = binary(float(2.0), BinaryOp::Sub, float(5.0));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(-3.0));
    }

    #[test]
    fn float_overflow() {
        let expr = binary(float(f64::MAX), BinaryOp::Mul, float(2.0));
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn float_underflow_to_zero_is_valid() {
        let expr = binary(float(f64::MIN_POSITIVE), BinaryOp::Div, float(f64::MAX));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(0.0));
    }

    // Mixed integer and floating-point arithmetic

    #[test]
    fn integer_plus_float() {
        let expr = binary(number(2), BinaryOp::Add, float(3.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(5.5));
    }

    #[test]
    fn float_plus_integer() {
        let expr = binary(float(2.5), BinaryOp::Add, number(3));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(5.5));
    }

    #[test]
    fn integer_minus_float() {
        let expr = binary(number(5), BinaryOp::Sub, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(2.5));
    }

    #[test]
    fn float_minus_integer() {
        let expr = binary(float(5.5), BinaryOp::Sub, number(2));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(3.5));
    }

    #[test]
    fn integer_times_float() {
        let expr = binary(number(3), BinaryOp::Mul, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(7.5));
    }

    #[test]
    fn float_times_integer() {
        let expr = binary(float(2.5), BinaryOp::Mul, number(3));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(7.5));
    }

    // True division

    #[test]
    fn integer_true_division() {
        let expr = binary(number(6), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(3.0));
    }

    #[test]
    fn integer_non_exact_division() {
        let expr = binary(number(5), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(2.5));
    }

    #[test]
    fn mixed_integer_float_division() {
        let expr = binary(number(5), BinaryOp::Div, float(2.0));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(2.5));
    }

    #[test]
    fn mixed_float_integer_division() {
        let expr = binary(float(5.0), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(2.5));
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn minimum_integer_divided_by_negative_one() {
        let expr = binary(number(i64::MIN), BinaryOp::Div, number(-1));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(-(i64::MIN as f64)));
    }

    // Division by zero

    #[test]
    fn integer_division_by_zero() {
        let expr = binary(number(5), BinaryOp::Div, number(0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn float_division_by_zero() {
        let expr = binary(float(5.0), BinaryOp::Div, float(0.0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn float_division_by_negative_zero() {
        let expr = binary(float(5.0), BinaryOp::Div, float(-0.0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn integer_division_by_float_zero() {
        let expr = binary(number(5), BinaryOp::Div, float(0.0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn float_division_by_integer_zero() {
        let expr = binary(float(5.0), BinaryOp::Div, number(0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn zero_divided_by_zero() {
        let expr = binary(number(0), BinaryOp::Div, number(0));
        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    // Nested expressions

    #[test]
    fn nested_integer_expression() {
        let expr = binary(
            number(1),
            BinaryOp::Add,
            binary(
                number(2),
                BinaryOp::Mul,
                binary(number(3), BinaryOp::Add, number(4)),
            ),
        );

        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(15));
    }

    #[test]
    fn nested_mixed_expression() {
        let expr = binary(
            number(2),
            BinaryOp::Mul,
            binary(float(3.5), BinaryOp::Add, number(1)),
        );

        assert_eq!(evaluate(&expr).unwrap(), Value::Float(9.0));
    }

    #[test]
    fn nested_expression_with_division() {
        let expr = binary(
            binary(number(10), BinaryOp::Add, number(2)),
            BinaryOp::Div,
            number(3),
        );

        assert_eq!(evaluate(&expr).unwrap(), Value::Float(4.0));
    }

    #[test]
    fn nested_expression_preserves_integer_type() {
        let expr = binary(
            binary(number(2), BinaryOp::Mul, number(3)),
            BinaryOp::Add,
            number(4),
        );

        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(10));
    }

    #[test]
    fn nested_overflow() {
        let expr = binary(
            binary(number(i64::MAX), BinaryOp::Add, number(1)),
            BinaryOp::Mul,
            number(2),
        );

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    // Floating-point input validation

    #[test]
    fn nan_input() {
        let expr = float(f64::NAN);
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn infinity_input() {
        let expr = float(f64::INFINITY);
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn negative_infinity_input() {
        let expr = float(f64::NEG_INFINITY);
        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    // Unary operators

    #[test]
    fn unary_plus_integer() {
        let expr = unary(UnaryOp::Plus, number(5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(5));
    }

    #[test]
    fn unary_minus_integer() {
        let expr = unary(UnaryOp::Negate, number(5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(-5));
    }

    #[test]
    fn unary_plus_float() {
        let expr = unary(UnaryOp::Plus, float(5.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(5.5));
    }

    #[test]
    fn unary_minus_float() {
        let expr = unary(UnaryOp::Negate, float(5.5));
        assert_eq!(evaluate(&expr).unwrap(), Value::Float(-5.5));
    }

    #[test]
    fn double_negation() {
        let expr = unary(UnaryOp::Negate, unary(UnaryOp::Negate, number(5)));

        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(5));
    }

    #[test]
    fn nested_unary_operators() {
        let expr = unary(UnaryOp::Plus, unary(UnaryOp::Negate, number(5)));

        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(-5));
    }

    #[test]
    fn unary_operator_on_binary_expression() {
        let expr = unary(UnaryOp::Negate, binary(number(2), BinaryOp::Add, number(3)));

        assert_eq!(evaluate(&expr).unwrap(), Value::Integer(-5));
    }

    #[test]
    fn unary_operator_on_floating_point_expression() {
        let expr = unary(
            UnaryOp::Negate,
            binary(float(2.5), BinaryOp::Add, float(1.5)),
        );

        assert_eq!(evaluate(&expr).unwrap(), Value::Float(-4.0));
    }

    #[test]
    fn unary_negation_of_minimum_integer_overflows() {
        let expr = unary(UnaryOp::Negate, number(i64::MIN));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn unary_negation_of_nan() {
        let expr = unary(UnaryOp::Negate, float(f64::NAN));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn unary_negation_of_infinity() {
        let expr = unary(UnaryOp::Negate, float(f64::INFINITY));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    // [`std::fmt::Display`] testing

    #[test]
    fn value_display() {
        assert_eq!(Value::Integer(42).to_string(), "42");
        assert_eq!(Value::Float(3.5).to_string(), "3.5");
    }

    #[test]
    fn evaluation_error_display() {
        assert_eq!(EvaluationError::Overflow.to_string(), "arithmetic overflow");

        assert_eq!(
            EvaluationError::DivisionByZero.to_string(),
            "division by zero"
        );
    }
}
