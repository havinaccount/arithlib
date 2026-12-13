/// Custom error types for Evaluation Errors
#[derive(Debug)]
pub enum EvaluationError {
    /// Division on zero after evaluation
    DivisionByZero,
    /// The result is bigger than `i64` limits
    Overflow,
}

use crate::{BinaryOp, Expr};

/// Evaluates an AST and returns its integer result.
///
/// The AST is assumed to be well-formed. This function does not validate
/// structure beyond what the type system enforces — malformed `Expr` values
/// constructed by hand rather than by [`crate::parser::parse`] may produce surprising
/// results.
///
/// # Errors
///
/// Returns [`EvaluationError::Overflow`] if any intermediate arithmetic
/// operation exceeds the range of `i64`, or
/// [`EvaluationError::DivisionByZero`] if a division has a zero divisor.
///
/// # Examples
///
/// Evaluating a valid AST:
///
/// ```
/// use arithlib::{parse, tokenize, evaluate};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let ast = parse(tokenize("1 + 2 * (3 + 4)")?)?;
/// assert_eq!(evaluate(&ast)?, 15.0);
/// # Ok(())
/// # }
/// ```
#[allow(clippy::cast_precision_loss)] // I have took the risk, but because of the machinery it's going to be all f64 for now
pub fn evaluate(expr: &Expr) -> Result<f64, EvaluationError> {
    match expr {
        Expr::Number(n) => Ok(*n as f64),
        Expr::FloatingPoint(n) => validate_result(*n),
        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let lhs = evaluate(left)?;
            let rhs = evaluate(right)?;
            match operator {
                BinaryOp::Add => validate_result(lhs + rhs),
                BinaryOp::Sub => validate_result(lhs - rhs),
                BinaryOp::Mul => validate_result(lhs * rhs),
                BinaryOp::Div => {
                    if rhs == 0.0 {
                        return Err(EvaluationError::DivisionByZero);
                    }
                    // checked_div, not `/`, so i64::MIN / -1 reports Overflow
                    // instead of panicking in debug or wrapping in release
                    validate_result(lhs / rhs)
                }
            }
        }
    }
}

fn validate_result(value: f64) -> Result<f64, EvaluationError> {
    if !value.is_finite() {
        return Err(EvaluationError::Overflow);
    }

    Ok(value)
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaluationError::Overflow => write!(f, "integer overflow"),
            EvaluationError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

impl std::error::Error for EvaluationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Expr;

    fn number(n: i64) -> Expr {
        Expr::Number(n)
    }

    fn float(n: f64) -> Expr {
        Expr::FloatingPoint(n)
    }

    fn binary(left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    // BASIC ARITHMETIC

    #[test]
    fn evaluate_integer() {
        assert_eq!(evaluate(&number(42)).unwrap(), 42.0);
    }

    #[test]
    fn evaluate_float() {
        assert_eq!(evaluate(&float(42.5)).unwrap(), 42.5);
    }

    #[test]
    fn addition() {
        let expr = binary(number(10), BinaryOp::Add, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 15.0);
    }

    #[test]
    fn subtraction() {
        let expr = binary(number(10), BinaryOp::Sub, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 5.0);
    }

    #[test]
    fn multiplication() {
        let expr = binary(number(10), BinaryOp::Mul, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 50.0);
    }

    #[test]
    fn division() {
        let expr = binary(number(20), BinaryOp::Div, number(5));
        assert_eq!(evaluate(&expr).unwrap(), 4.0);
    }

    // FLOATING-POINT ARITHMETIC

    #[test]
    fn float_addition() {
        let expr = binary(float(1.5), BinaryOp::Add, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), 4.0);
    }

    #[test]
    fn float_subtraction() {
        let expr = binary(float(5.5), BinaryOp::Sub, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), 3.0);
    }

    #[test]
    fn float_multiplication() {
        let expr = binary(float(2.5), BinaryOp::Mul, float(4.0));
        assert_eq!(evaluate(&expr).unwrap(), 10.0);
    }

    #[test]
    fn float_division() {
        let expr = binary(float(7.5), BinaryOp::Div, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), 3.0);
    }

    // MIXED NUMERIC TYPES

    #[test]
    fn integer_plus_float() {
        let expr = binary(number(2), BinaryOp::Add, float(2.5));
        assert_eq!(evaluate(&expr).unwrap(), 4.5);
    }

    #[test]
    fn float_plus_integer() {
        let expr = binary(float(2.5), BinaryOp::Add, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 4.5);
    }

    #[test]
    fn integer_times_float() {
        let expr = binary(number(3), BinaryOp::Mul, float(1.5));
        assert_eq!(evaluate(&expr).unwrap(), 4.5);
    }

    #[test]
    fn float_divided_by_integer() {
        let expr = binary(float(7.5), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 3.75);
    }

    // TRUE DIVISION

    #[test]
    fn integer_division_returns_float() {
        let expr = binary(number(5), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 2.5);
    }

    #[test]
    fn exact_integer_division_returns_float() {
        let expr = binary(number(6), BinaryOp::Div, number(2));
        assert_eq!(evaluate(&expr).unwrap(), 3.0);
    }

    // NEGATIVE RESULTS

    #[test]
    fn negative_result() {
        let expr = binary(number(3), BinaryOp::Sub, number(8));
        assert_eq!(evaluate(&expr).unwrap(), -5.0);
    }

    #[test]
    fn negative_float_result() {
        let expr = binary(float(2.5), BinaryOp::Sub, float(5.0));
        assert_eq!(evaluate(&expr).unwrap(), -2.5);
    }

    // NESTED EXPRESSIONS

    #[test]
    fn nested_addition() {
        let expr = binary(
            binary(number(1), BinaryOp::Add, number(2)),
            BinaryOp::Add,
            number(3),
        );

        assert_eq!(evaluate(&expr).unwrap(), 6.0);
    }

    #[test]
    fn nested_precedence() {
        let expr = binary(
            number(1),
            BinaryOp::Add,
            binary(float(2.5), BinaryOp::Mul, number(2)),
        );

        assert_eq!(evaluate(&expr).unwrap(), 6.0);
    }

    #[test]
    fn deeply_nested_expression() {
        let expr = binary(
            binary(float(1.5), BinaryOp::Add, number(2)),
            BinaryOp::Sub,
            binary(
                number(1),
                BinaryOp::Mul,
                binary(float(4.0), BinaryOp::Div, number(2)),
            ),
        );

        assert_eq!(evaluate(&expr).unwrap(), 1.5);
    }

    // DIVISION ERRORS

    #[test]
    fn division_by_zero() {
        let expr = binary(number(10), BinaryOp::Div, number(0));

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn float_division_by_zero() {
        let expr = binary(float(10.5), BinaryOp::Div, float(0.0));

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn negative_zero_division() {
        let expr = binary(float(10.0), BinaryOp::Div, float(-0.0));

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    #[test]
    fn nested_division_by_zero() {
        let expr = binary(
            number(1),
            BinaryOp::Div,
            binary(number(2), BinaryOp::Sub, number(2)),
        );

        assert!(matches!(
            evaluate(&expr),
            Err(EvaluationError::DivisionByZero)
        ));
    }

    // FLOATING-POINT OVERFLOW

    #[test]
    fn float_addition_overflow() {
        let expr = binary(float(f64::MAX), BinaryOp::Add, float(f64::MAX));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn float_multiplication_overflow() {
        let expr = binary(float(f64::MAX), BinaryOp::Mul, float(2.0));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    #[test]
    fn float_division_overflow() {
        let expr = binary(float(1.0), BinaryOp::Div, float(f64::from_bits(1)));

        assert!(matches!(evaluate(&expr), Err(EvaluationError::Overflow)));
    }

    // NON-FINITE INPUTS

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
}
