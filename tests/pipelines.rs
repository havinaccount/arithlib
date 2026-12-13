use arithlib::{CalculateError, EvaluationError, LexerError, calculate};

#[test]
fn basic_addition() {
    assert!(matches!(calculate("1 + 2"), Ok(3.0)));
}

#[test]
fn basic_subtraction() {
    assert!(matches!(calculate("10 - 4"), Ok(6.0)));
}

#[test]
fn basic_multiplication() {
    assert!(matches!(calculate("5 * 3"), Ok(15.0)));
}

#[test]
fn basic_division() {
    assert!(matches!(calculate("20 / 4"), Ok(5.0)));
}

#[test]
fn operator_precedence() {
    assert!(matches!(calculate("1 + 2 * 3"), Ok(7.0)));
}

#[test]
fn parentheses_override_precedence() {
    assert!(matches!(calculate("(1 + 2) * 3"), Ok(9.0)));
}

#[test]
fn nested_parentheses() {
    assert!(matches!(calculate("((2 + 3) * (4 - 1))"), Ok(15.0)));
}

#[test]
fn complex_expression() {
    assert!(matches!(calculate("1 + 2 - 1 * (4 / 2)"), Ok(1.0)));
}

#[test]
fn addition_is_left_associative() {
    assert!(matches!(calculate("10 + 5 + 2"), Ok(17.0)));
}

#[test]
fn subtraction_is_left_associative() {
    assert!(matches!(calculate("10 - 5 - 2"), Ok(3.0)));
}

#[test]
fn division_is_left_associative() {
    assert!(matches!(calculate("100 / 5 / 2"), Ok(10.0)));
}

#[test]
fn multiplication_is_left_associative() {
    assert!(matches!(calculate("2 * 3 * 4"), Ok(24.0)));
}

#[test]
fn division() {
    assert!(matches!(calculate("7 / 2"), Ok(3.5)));
}

#[test]
fn whitespace_handling() {
    assert!(matches!(calculate("  10   +   20 * 2  "), Ok(50.0)));
}

#[test]
fn negative_result() {
    assert!(matches!(calculate("3 - 8"), Ok(-5.0)));
}

#[test]
fn division_by_zero_is_an_error() {
    assert!(matches!(
        calculate("1 / 0"),
        Err(CalculateError::Evaluation(EvaluationError::DivisionByZero))
    ));
}

#[test]
fn trailing_operator_is_an_error() {
    assert!(matches!(
        calculate("1 +"),
        Err(CalculateError::Lexer(LexerError::UnexpectedEndOfInput))
    ));
}

#[test]
fn unclosed_paren_is_an_error() {
    assert!(matches!(
        calculate("(1 + 2"),
        Err(CalculateError::Lexer(LexerError::UnclosedParenthesis))
    ));
}

#[test]
fn unexpected_character_is_an_error() {
    assert!(matches!(
        calculate("1 $ 2"),
        Err(CalculateError::Lexer(LexerError::InvalidCharacter('$')))
    ));
}

// FLOATING-POINT LITERALS

#[test]
fn basic_float() {
    assert!(matches!(calculate("1.5"), Ok(1.5)));
}

#[test]
fn decimal_without_leading_zero() {
    assert!(matches!(calculate(".5"), Ok(0.5)));
}

#[test]
fn decimal_without_trailing_digits() {
    assert!(matches!(calculate("12."), Ok(12.0)));
}

// FLOATING-POINT ARITHMETIC

#[test]
fn float_addition() {
    assert!(matches!(calculate("1.5 + 2.5"), Ok(4.0)));
}

#[test]
fn float_subtraction() {
    assert!(matches!(calculate("7.5 - 2.5"), Ok(5.0)));
}

#[test]
fn float_multiplication() {
    assert!(matches!(calculate("2.5 * 4"), Ok(10.0)));
}

#[test]
fn float_division() {
    assert!(matches!(calculate("7.5 / 2.5"), Ok(3.0)));
}

// MIXED ARITHMETIC

#[test]
fn mixed_addition() {
    assert!(matches!(calculate("2 + 2.5"), Ok(4.5)));
}

#[test]
fn mixed_multiplication() {
    assert!(matches!(calculate("3 * 1.5"), Ok(4.5)));
}

#[test]
fn true_division() {
    assert!(matches!(calculate("5 / 2"), Ok(2.5)));
}

// FLOATING-POINT PRECEDENCE

#[test]
fn float_operator_precedence() {
    assert!(matches!(calculate("1.5 + 2 * 3.5"), Ok(8.5)));
}

#[test]
fn float_parentheses() {
    assert!(matches!(calculate("(1.5 + 2.5) * 2"), Ok(8.0)));
}

// INVALID FLOATING-POINT EXPRESSIONS

#[test]
fn multiple_decimal_points_are_an_error() {
    assert!(calculate("1.2.3").is_err());
}

#[test]
fn consecutive_decimal_points_are_an_error() {
    assert!(calculate("1..2").is_err());
}

#[test]
fn standalone_decimal_point_is_an_error() {
    assert!(calculate(".").is_err());
}

// FLOATING-POINT OVERFLOW

#[test]
fn float_overflow_is_an_error() {
    let expr = arithlib::Expr::Binary {
        left: Box::new(arithlib::Expr::FloatingPoint(f64::MAX)),
        operator: arithlib::BinaryOp::Mul,
        right: Box::new(arithlib::Expr::FloatingPoint(2.0)),
    };

    assert!(matches!(
        arithlib::evaluate(&expr),
        Err(EvaluationError::Overflow)
    ));
}
