use crate::{
    evaluator::{EvaluationError, Value, evaluate},
    parser::{ParserError, parse},
    token::{LexerError, tokenize},
};

/// Custom type for calculation errors
#[derive(Debug)]
pub enum CalculateError {
    /// A wrapper for a Lexer error
    Lexer(LexerError),
    /// A wrapper for a Parser error
    Parser(ParserError),
    /// A wrapper for a Evaluation error
    Evaluation(EvaluationError),
}

/// Evaluates an arithmetic expression and returns its result as a [`Value`].
///
/// The returned value is either [`Value::Integer`] or [`Value::Float`], depending on the expression and the operations performed.
///
/// # Errors
///
/// Returns a [`CalculateError`] wrapping whichever stage failed:
///
/// - [`CalculateError::Lexer`] if the input contains an invalid character.
/// - [`CalculateError::Parser`] if the tokens don't form a valid expression, such as a trailing operator or an unmatched parenthesis.
/// - [`CalculateError::Evaluation`] if the expression is syntactically valid but fails during evaluation, such as through arithmetic overflow or division by zero.
///
/// # Examples
///
/// ```rust
/// use arithlib::{calculate, Value};
///
/// # fn main() -> Result<(), arithlib::CalculateError> {
/// assert_eq!(calculate("1 + 2 * 3")?, Value::Integer(7));
/// assert_eq!(calculate("1 / 2")?, Value::Float(0.5));
/// # Ok(())
/// # }
/// ```
pub fn calculate(input: &str) -> Result<Value, CalculateError> {
    let tokens = Result::map_err(tokenize(input), CalculateError::Lexer)?;
    let expr = Result::map_err(parse(tokens), CalculateError::Parser)?;

    match evaluate(&expr) {
        Ok(num) => Ok(num),
        Err(err) => Err(CalculateError::Evaluation(err)),
    }
}

// calculate.rs
impl std::fmt::Display for CalculateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalculateError::Lexer(e) => write!(f, "lexer error: {e}"),
            CalculateError::Parser(e) => write!(f, "parser error: {e}"),
            CalculateError::Evaluation(e) => write!(f, "evaluation error: {e}"),
        }
    }
}

impl std::error::Error for CalculateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CalculateError::Lexer(e) => Some(e),
            CalculateError::Parser(e) => Some(e),
            CalculateError::Evaluation(e) => Some(e),
        }
    }
}
