use crate::{
    evaluator::{EvaluationError, evaluate},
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

/// Evaluates an arithmetic expression and returns its integer result.
///
/// # Errors
///
/// Returns a [`CalculateError`] wrapping whichever stage failed:
///
/// - [`CalculateError::Lexer`] — the input contained a character that
///   isn't part of a valid token.
/// - [`CalculateError::Parser`] — the tokens didn't form a valid expression
///   (e.g. a trailing operator or an unclosed parenthesis).
/// - [`CalculateError::Evaluation`] — the expression was syntactically valid
///   but failed at evaluation (overflow or division by zero).
///
/// # Examples
///
/// ```
/// use arithlib::calculate;
///
/// # fn main() -> Result<(), arithlib::CalculateError> {
/// assert!(matches!(calculate("1 + 2 * 3"), Ok(7.0)));
/// assert!(calculate("1 / 0").is_err());
/// # Ok(())
/// # }
/// ```
pub fn calculate(input: &str) -> Result<f64, CalculateError> {
    let tokens = Result::map_err(tokenize(input), CalculateError::Lexer)?;
    let expr = Result::map_err(parse(tokens), CalculateError::Parser)?;

    Result::map_err(evaluate(&expr), CalculateError::Evaluation)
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

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}
