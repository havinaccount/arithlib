// parser.rs

use crate::token::Token;

/// A binary arithmetic operator.
///
/// [`BinaryOp`] is what [`Expr::Binary`] holds in its `op` field. Unlike
/// [`Token`](crate::Token), which also represents numbers and parentheses,
/// a [`BinaryOp`] value can only ever be one of the six arithmetic operators —
/// so an AST built with this type cannot contain an invalid operator.
///
/// # Examples
///
/// ```
/// use arithlib::BinaryOp;
///
/// # fn main() {
/// let op = BinaryOp::Add;
/// assert_eq!(op, BinaryOp::Add);
/// assert_ne!(op, BinaryOp::Mul);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// Addition (`+`).
    Add,

    /// Subtraction (`-`).
    Sub,

    /// Multiplication (`*`).
    Mul,

    /// Division (`/`).
    ///
    /// Integer division truncates toward zero, and division by zero is
    /// reported as [`EvaluationError::DivisionByZero`](crate::EvaluationError::DivisionByZero)
    /// rather than panicking.
    Div,

    /// Remainder (`%`).
    ///
    /// Taking the remainder as integer truncates toward zero, and division by zero is
    /// reported as [`EvaluationError::DivisionByZero`](crate::EvaluationError::DivisionByZero)
    /// rather than panicking.
    Mod,

    /// Exponentiation (`^`);
    Exp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Negate,
}

/// An expression consisting of two operands and a binary operator.
///
/// The operands are evaluated according to the operator's semantics.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// An integer literal.
    Number(i64),

    /// A floating point number.
    FloatingPoint(f64),

    /// A binary operation between two expressions.
    Binary {
        /// The left-hand operand.
        left: Box<Expr>,

        /// The operator applied to both operands.
        operator: BinaryOp,

        /// The right-hand operand.
        right: Box<Expr>,
    },

    /// A unary operation before an operand
    Unary {
        /// The operator
        operator: UnaryOp,
        /// The operand
        operand: Box<Expr>, // pretty self-explanatory descriptions
    },
}

/// Errors that can occur while parsing an expression.
#[derive(Debug)]
pub enum ParserError {
    /// The token stream ended before the expression was complete.
    UnexpectedEnd,

    /// An opening parenthesis has no matching closing parenthesis.
    MissingClosingParenthesis,

    /// An unexpected token was encountered during parsing.
    UnexpectedToken(Token),
}

// `pub(crate)` since it's only used in this file and [`crate::calculate::calculate`]
pub(crate) struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl BinaryOp {
    fn from_token(tok: &Token) -> Option<Self> {
        match tok {
            Token::Plus => Some(BinaryOp::Add),
            Token::Minus => Some(BinaryOp::Sub),
            Token::Multiply => Some(BinaryOp::Mul),
            Token::Divide => Some(BinaryOp::Div),
            Token::Modulo => Some(BinaryOp::Mod),
            Token::Exponent => Some(BinaryOp::Exp),
            _ => None,
        }
    }
}

// parse_expression()
//     └── parse_term()
//           └── parse_unary()
//                 └── parse_power()
//                       └── parse_factor()
// Note the fucking precedence

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position) // Get the token at current position 
    }
    fn advance(&mut self) -> Option<Token> {
        let expr = Parser::peek(self)?; // Get a view over the token at current position
        let cloned_token: Token = Clone::clone(expr); // Clone the token

        // Mozilla please add the `++self.position` syntax
        self.position += 1; // Increment the position by one

        Some(cloned_token)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParserError> {
        // Consume the operator and turn it into an error if not valid
        let token = self.advance().ok_or(ParserError::UnexpectedEnd)?;

        match token {
            Token::Number(value) => Ok(Expr::Number(value)),
            Token::FloatingPoint(value) => Ok(Expr::FloatingPoint(value)),
            Token::LeftParen => {
                let expr = self.parse_expression()?;

                match self.advance() {
                    Some(Token::RightParen) => Ok(expr),
                    _ => Err(ParserError::MissingClosingParenthesis),
                }
            }
            other => Err(ParserError::UnexpectedToken(other)),
        }
    }

    fn parse_unary(&mut self) -> Result<Expr, ParserError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.advance(); // Consume the operator
                let operand = self.parse_unary()?; // Parse it recursively
                Ok(Expr::Unary {
                    operator: UnaryOp::Plus,
                    operand: Box::new(operand), // i love heap allocations and FUCKING HATE THEM AT THE SAME TIME
                })
            }

            Some(Token::Minus) => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    operator: UnaryOp::Negate,
                    operand: Box::new(operand),
                })
            }

            _ => self.parse_power(),
        }
    }

    fn parse_expression(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_term()?;

        while let Some(op) = self.peek().and_then(BinaryOp::from_token) {
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_unary()?;

        while let Some(op) = self.peek().and_then(BinaryOp::from_token) {
            // only [`BinaryOp::Mul`]/[`BinaryOp::Div`] and [`BinaryOp::Mod`] belong at the term level
            if !matches!(op, BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod) {
                break;
            }
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, ParserError> {
        let left = self.parse_factor()?;

        if matches!(self.peek(), Some(Token::Exponent)) {
            self.advance();

            let right = self.parse_unary()?;

            Ok(Expr::Binary {
                left: Box::new(left),
                operator: BinaryOp::Exp,
                right: Box::new(right),
            })
        } else {
            Ok(left)
        }
    }
}

/// Parses a token stream into an expression tree.
///
/// Consumes the provided tokens, parses an expression, and verifies that
/// the entire token stream has been consumed.
///
/// The resulting expression tree preserves operator precedence and
/// left associativity.
///
/// # Arguments
///
/// * `tokens` - The tokens representing the expression to parse.
///
/// # Returns
///
/// Returns an [`Expr`] representing the parsed expression.
///
/// # Errors
///
/// Returns [`ParserError::UnexpectedEnd`] if the token stream ends
/// before the expression is complete.
///
/// Returns [`ParserError::MissingClosingParenthesis`] if an opening
/// parenthesis has no matching closing parenthesis.
///
/// Returns [`ParserError::UnexpectedToken`] if the token stream contains
/// an invalid token or contains unconsumed tokens after parsing.
///
/// # Examples
///
/// ```
/// use arithlib::{parse, tokenize};
///
/// # fn main() {
/// let tokens = tokenize("1 + 2 * 3").unwrap();
/// let expr = parse(tokens).unwrap();
/// # }
/// ```
pub fn parse(tokens: Vec<Token>) -> Result<Expr, ParserError> {
    let mut parser = Parser::new(tokens);
    let expr = parser.parse_expression()?;

    if parser.position != parser.tokens.len() {
        let peeked = match parser.peek() {
            Some(tok) => tok.clone(), // I'm accepting the god mighty power of cloning
            None => return Err(ParserError::UnexpectedEnd),
        };

        return Err(ParserError::UnexpectedToken(peeked));
    }

    Ok(expr)
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::UnexpectedToken(t) => write!(f, "unexpected token: {t:?}"),
            ParserError::UnexpectedEnd => write!(f, "unexpected end of input"),
            ParserError::MissingClosingParenthesis => write!(f, "unmatched parenthesis"),
        }
    }
}

impl std::error::Error for ParserError {}

#[cfg(test)]
mod tests {
    use super::*;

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

    // TOKEN HELPERS

    fn integer(n: i64) -> Token {
        Token::Number(n)
    }

    fn floating(n: f64) -> Token {
        Token::FloatingPoint(n)
    }

    fn tokens(tokens: Vec<Token>) -> Result<Expr, ParserError> {
        parse(tokens)
    }

    fn unary(operator: UnaryOp, operand: Expr) -> Expr {
        Expr::Unary {
            operator,
            operand: Box::new(operand),
        }
    }

    // BASIC EXPRESSIONS

    #[test]
    fn single_number() {
        assert_eq!(tokens(vec![integer(123)]).unwrap(), number(123));
    }

    #[test]
    fn addition() {
        assert_eq!(
            tokens(vec![integer(1), Token::Plus, integer(2)]).unwrap(),
            binary(number(1), BinaryOp::Add, number(2))
        );
    }

    #[test]
    fn subtraction() {
        assert_eq!(
            tokens(vec![integer(5), Token::Minus, integer(3)]).unwrap(),
            binary(number(5), BinaryOp::Sub, number(3))
        );
    }

    // OPERATOR PRECEDENCE

    #[test]
    fn multiplication_precedence() {
        assert_eq!(
            tokens(vec![
                integer(1),
                Token::Plus,
                integer(2),
                Token::Multiply,
                integer(3),
            ])
            .unwrap(),
            binary(
                number(1),
                BinaryOp::Add,
                binary(number(2), BinaryOp::Mul, number(3))
            )
        );
    }

    #[test]
    fn division_precedence() {
        assert_eq!(
            tokens(vec![
                integer(10),
                Token::Minus,
                integer(8),
                Token::Divide,
                integer(2),
            ])
            .unwrap(),
            binary(
                number(10),
                BinaryOp::Sub,
                binary(number(8), BinaryOp::Div, number(2))
            )
        );
    }

    #[test]
    fn complex_precedence() {
        assert_eq!(
            tokens(vec![
                integer(1),
                Token::Plus,
                integer(2),
                Token::Minus,
                integer(3),
                Token::Multiply,
                integer(4),
                Token::Divide,
                integer(2),
            ])
            .unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Sub,
                binary(
                    binary(number(3), BinaryOp::Mul, number(4)),
                    BinaryOp::Div,
                    number(2)
                )
            )
        );
    }

    // ASSOCIATIVITY

    #[test]
    fn addition_is_left_associative() {
        assert_eq!(
            tokens(vec![
                integer(1),
                Token::Plus,
                integer(2),
                Token::Plus,
                integer(3),
            ])
            .unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Add,
                number(3)
            )
        );
    }

    #[test]
    fn subtraction_is_left_associative() {
        assert_eq!(
            tokens(vec![
                integer(10),
                Token::Minus,
                integer(5),
                Token::Minus,
                integer(2),
            ])
            .unwrap(),
            binary(
                binary(number(10), BinaryOp::Sub, number(5)),
                BinaryOp::Sub,
                number(2)
            )
        );
    }

    #[test]
    fn multiplication_is_left_associative() {
        assert_eq!(
            tokens(vec![
                integer(2),
                Token::Multiply,
                integer(3),
                Token::Multiply,
                integer(4),
            ])
            .unwrap(),
            binary(
                binary(number(2), BinaryOp::Mul, number(3)),
                BinaryOp::Mul,
                number(4)
            )
        );
    }

    #[test]
    fn division_is_left_associative() {
        assert_eq!(
            tokens(vec![
                integer(20),
                Token::Divide,
                integer(5),
                Token::Divide,
                integer(2),
            ])
            .unwrap(),
            binary(
                binary(number(20), BinaryOp::Div, number(5)),
                BinaryOp::Div,
                number(2)
            )
        );
    }

    // PARENTHESES

    #[test]
    fn simple_parentheses() {
        assert_eq!(
            tokens(vec![Token::LeftParen, integer(123), Token::RightParen,]).unwrap(),
            number(123)
        );
    }

    #[test]
    fn parentheses_override_precedence() {
        assert_eq!(
            tokens(vec![
                Token::LeftParen,
                integer(1),
                Token::Plus,
                integer(2),
                Token::RightParen,
                Token::Multiply,
                integer(3),
            ])
            .unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Mul,
                number(3)
            )
        );
    }

    #[test]
    fn nested_parentheses() {
        assert_eq!(
            tokens(vec![
                Token::LeftParen,
                Token::LeftParen,
                integer(1),
                Token::Plus,
                integer(2),
                Token::RightParen,
                Token::Multiply,
                Token::LeftParen,
                integer(3),
                Token::Plus,
                integer(4),
                Token::RightParen,
                Token::RightParen,
            ])
            .unwrap(),
            binary(
                binary(number(1), BinaryOp::Add, number(2)),
                BinaryOp::Mul,
                binary(number(3), BinaryOp::Add, number(4))
            )
        );
    }

    // INVALID INPUT

    #[test]
    fn empty_input() {
        assert!(matches!(tokens(vec![]), Err(ParserError::UnexpectedEnd)));
    }

    #[test]
    fn trailing_operator() {
        assert!(matches!(
            tokens(vec![integer(1), Token::Plus]),
            Err(ParserError::UnexpectedEnd)
        ));
    }

    #[test]
    fn missing_closing_parenthesis() {
        assert!(matches!(
            tokens(vec![Token::LeftParen, integer(1), Token::Plus, integer(2),]),
            Err(ParserError::MissingClosingParenthesis)
        ));
    }

    #[test]
    fn unexpected_closing_parenthesis() {
        assert!(matches!(
            tokens(vec![integer(1), Token::Plus, integer(2), Token::RightParen,]),
            Err(ParserError::UnexpectedToken(_))
        ));
    }

    #[test]
    fn empty_parentheses() {
        assert!(matches!(
            tokens(vec![Token::LeftParen, Token::RightParen]),
            Err(ParserError::UnexpectedToken(Token::RightParen))
        ));
    }

    #[test]
    fn unconsumed_tokens() {
        assert!(matches!(
            tokens(vec![integer(1), Token::Plus, integer(2), integer(3),]),
            Err(ParserError::UnexpectedToken(_))
        ));
    }

    // FLOATING POINT NUMBERS

    #[test]
    fn floating_point_literals() {
        assert_eq!(tokens(vec![floating(1.5)]).unwrap(), float(1.5));
        assert_eq!(tokens(vec![floating(0.5)]).unwrap(), float(0.5));
        assert_eq!(tokens(vec![floating(12.0)]).unwrap(), float(12.0));
    }

    #[test]
    fn mixed_numeric_expressions() {
        assert_eq!(
            tokens(vec![integer(1), Token::Plus, floating(2.5)]).unwrap(),
            binary(number(1), BinaryOp::Add, float(2.5))
        );

        assert!(tokens(vec![integer(2), Token::Multiply, floating(3.5),]).is_ok());

        assert!(tokens(vec![floating(5.5), Token::Divide, integer(2),]).is_ok());
    }

    #[test]
    fn floating_point_precedence() {
        assert!(
            tokens(vec![
                floating(1.5),
                Token::Plus,
                integer(2),
                Token::Multiply,
                integer(3),
            ])
            .is_ok()
        );

        assert!(
            tokens(vec![
                integer(2),
                Token::Multiply,
                floating(3.5),
                Token::Plus,
                integer(1),
            ])
            .is_ok()
        );
    }

    #[test]
    fn floating_point_parentheses() {
        assert!(
            tokens(vec![
                Token::LeftParen,
                floating(1.5),
                Token::Plus,
                floating(2.5),
                Token::RightParen,
            ])
            .is_ok()
        );
    }

    #[test]
    fn floating_point_left_associativity() {
        assert!(
            tokens(vec![
                floating(1.5),
                Token::Minus,
                floating(2.5),
                Token::Minus,
                floating(3.5),
            ])
            .is_ok()
        );
    }

    #[test]
    fn invalid_expressions() {
        let invalid = [
            vec![],
            vec![Token::Multiply, integer(2)],
            vec![integer(1), integer(2)],
            vec![Token::LeftParen, Token::RightParen],
            vec![integer(1), Token::Plus],
        ];

        for input in invalid {
            assert!(tokens(input).is_err());
        }
    }

    #[test]
    fn complex_expressions() {
        assert!(
            tokens(vec![
                floating(1.0),
                Token::Plus,
                Token::LeftParen,
                floating(2.0),
                Token::Multiply,
                Token::LeftParen,
                floating(3.0),
                Token::Plus,
                floating(4.0),
                Token::RightParen,
                Token::RightParen,
            ])
            .is_ok()
        );
    }

    // UNARY OPERATORS

    #[test]
    fn unary_plus() {
        assert_eq!(
            tokens(vec![Token::Plus, integer(5)]).unwrap(),
            unary(UnaryOp::Plus, number(5))
        );
    }

    #[test]
    fn unary_minus() {
        assert_eq!(
            tokens(vec![Token::Minus, integer(5)]).unwrap(),
            unary(UnaryOp::Negate, number(5))
        );
    }

    #[test]
    fn double_negation() {
        assert_eq!(
            tokens(vec![Token::Minus, Token::Minus, integer(5)]).unwrap(),
            unary(UnaryOp::Negate, unary(UnaryOp::Negate, number(5)))
        );
    }

    #[test]
    fn mixed_unary_operators() {
        assert_eq!(
            tokens(vec![Token::Minus, Token::Plus, integer(5)]).unwrap(),
            unary(UnaryOp::Negate, unary(UnaryOp::Plus, number(5)))
        );
    }

    #[test]
    fn unary_precedence() {
        assert_eq!(
            tokens(vec![Token::Minus, integer(2), Token::Multiply, integer(3),]).unwrap(),
            binary(unary(UnaryOp::Negate, number(2)), BinaryOp::Mul, number(3))
        );
    }

    #[test]
    fn unary_parentheses() {
        assert_eq!(
            tokens(vec![
                Token::Minus,
                Token::LeftParen,
                integer(2),
                Token::Plus,
                integer(3),
                Token::RightParen,
            ])
            .unwrap(),
            unary(UnaryOp::Negate, binary(number(2), BinaryOp::Add, number(3)))
        );
    }

    #[test]
    fn unary_float() {
        assert_eq!(
            tokens(vec![Token::Minus, floating(2.5)]).unwrap(),
            unary(UnaryOp::Negate, float(2.5))
        );
    }

    #[test]
    fn invalid_unary_expressions() {
        let invalid = [
            vec![Token::Plus],
            vec![Token::Minus],
            vec![Token::Multiply, integer(5)],
            vec![Token::Divide, integer(5)],
            vec![Token::Minus, Token::Multiply, integer(5)],
        ];

        for input in invalid {
            assert!(tokens(input).is_err());
        }
    }
}
