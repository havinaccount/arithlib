// token.rs

/// Custom data type for tokenization
#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    /// A `Number` type containing a `i64`
    Number(i64),
    /// A `FloatingPoint` type containing a `f64`, this type resembles a floating point number
    FloatingPoint(f64),
    /// Type for plus operator: `+`
    Plus,
    /// Type for minus operator: `-`
    Minus,
    /// Type for product operator (multiplication): `*`
    Multiply,
    /// Type for division operator: `/`
    Divide,
    /// Type for Modulo operator: `%`
    Modulo,
    /// Type for exponentiation operator: `^`
    Exponent,
    /// Type for resembling left parenthesis
    LeftParen,
    /// Type for resembling right parenthesis
    RightParen,
}

struct Lexer<'a> {
    input_ref: &'a str, // The reference to the original input with a custom lifetime
    chars: std::iter::Peekable<std::str::Chars<'a>>, // A view over the input
    tokens: Vec<Token>, // Storage for saving tokens
    number: String,     // The current number
    open_parentheses: usize, // Counter for open parenthesis
    is_float: bool,     // a flag for handling floating point bitches
}

impl<'a> Lexer<'a> {
    /// Construct a new struct of [`Lexer`] for parsing
    fn new(input: &'a str) -> Self {
        Self {
            input_ref: input,
            chars: input.chars().peekable(),
            tokens: Vec::new(),
            number: String::with_capacity(16),
            open_parentheses: 0,
            is_float: false,
        }
    }

    fn tokenize(mut self) -> Result<Vec<Token>, LexerError> {
        // I'm gonna consume since it only gets used one time and it's a internal struct
        while let Some(&c) = self.chars.peek() {
            match c {
                '+' | '-' | '*' | '/' | '%' | '^' => self.handle_operator(c)?,
                '(' => self.handle_left_parenthesis()?, // struct has a counter btw
                ')' => self.handle_right_parenthesis()?,
                '.' => self.handle_decimal_point()?,
                _ => self.handle_other(c)?,
            }
        }

        if self.open_parentheses > 0 {
            return Err(LexerError::UnclosedParenthesis);
        }

        self.push_number()?;

        if is_operator(self.tokens.last()) {
            // if the last token is an operator, ask the caller "wtf is this"
            return Err(LexerError::UnexpectedEndOfInput);
        }

        Ok(self.tokens)
    }

    /// A wrapper for pushing the number into the [`Token`] storage
    fn push_number(&mut self) -> Result<(), LexerError> {
        if !self.number.is_empty() {
            if is_operand(self.tokens.last()) {
                return Err(LexerError::MissingOperator);
            }

            if self.is_float {
                let parsed = self
                    .number
                    .parse::<f64>()
                    .map_err(|_| LexerError::InvalidNumber)?;

                self.tokens.push(Token::FloatingPoint(parsed));
            } else {
                let parsed = self
                    .number
                    .parse::<i64>()
                    .map_err(|_| LexerError::InvalidNumber)?;

                self.tokens.push(Token::Number(parsed));
            }

            self.number.clear();
            self.is_float = false;
        }

        Ok(())
    }

    fn handle_operator(&mut self, c: char) -> Result<(), LexerError> {
        self.push_number()?;

        /*
        if let Some(last_tok) = self.tokens.last()
            && matches!(last_tok, Token::Multiply | Token::Divide)
        {
            return Err(LexerError::DuplicateOperator);
        }
        */

        self.tokens.push(match c {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Multiply,
            '/' => Token::Divide,
            '%' => Token::Modulo,
            '^' => Token::Exponent,
            // SAFETY: The match operation in [`Lexer::tokenize`]
            // guarantees that this block of code is executed when
            // ['+', '-', '*', '/', '%', '^'] has appeared
            _ => unreachable!(),
        });

        self.chars.next();

        Ok(())
    }

    fn handle_left_parenthesis(&mut self) -> Result<(), LexerError> {
        self.push_number()?;

        if let Some(last) = self.tokens.last()
            && !matches!(
                last,
                Token::Plus
                    | Token::Minus
                    | Token::Divide
                    | Token::Multiply
                    | Token::Exponent
                    | Token::Modulo
                    | Token::LeftParen
            )
        {
            return Err(LexerError::MissingOperator);
        }

        self.open_parentheses += 1; // Increment the counter (can you please just give me the `++self.open_parenthesis;` syntax)
        self.tokens.push(Token::LeftParen); // Add the left parenthesis to the list
        self.chars.next();

        Ok(())
    }

    fn handle_right_parenthesis(&mut self) -> Result<(), LexerError> {
        self.push_number()?;

        if self.open_parentheses == 0 {
            return Err(LexerError::UnexpectedClosingParenthesis);
        }

        if matches!(
            self.tokens.last(),
            Some(Token::LeftParen | Token::Plus | Token::Divide | Token::Minus | Token::Multiply)
        ) {
            return Err(LexerError::MissingOperator);
        }

        self.open_parentheses -= 1;
        self.tokens.push(Token::RightParen);
        self.chars.next();

        Ok(())
    }

    fn handle_decimal_point(&mut self) -> Result<(), LexerError> {
        let c = '.';

        if self.input_ref == "." {
            return Err(LexerError::UnexpectedEndOfInput);
        }

        // HACKYHACK MF = do five million conditions that i know would've been easier
        if self.number.ends_with(c) {
            if self.is_float {
                return Err(LexerError::InvalidCharacter(c));
            }

            self.number.push('0');
            self.chars.next();
        } else if !self.number.is_empty() && !self.is_float {
            self.is_float = true;
            self.number.push(c);
            self.chars.next();
        } else if self.number.is_empty() {
            self.is_float = true;
            self.number.insert(0, '0');
            self.number.push(c);
            self.chars.next();
        } else {
            return Err(LexerError::InvalidCharacter(c));
        }

        Ok(())
    }

    fn handle_other(&mut self, c: char) -> Result<(), LexerError> {
        // Using ASCII comparing since numbers are all available in ASCII
        if c.is_ascii_digit() {
            if matches!(self.tokens.last(), Some(Token::RightParen)) {
                return Err(LexerError::MissingOperator);
            }

            self.number.push(c);
            self.chars.next();
        } else if !self.number.is_empty() {
            if let Some(character) = self.number.chars().last()
                && character != '.'
                && !character.is_ascii_digit()
            {
                return Err(LexerError::InvalidCharacter(character));
            }

            self.push_number()?;
            self.chars.next();
        } else if c.is_ascii_whitespace() {
            self.push_number()?;
            self.chars.next();
        } else {
            return Err(LexerError::InvalidCharacter(c));
        }

        Ok(())
    }
}

/// Errors that can occur during lexical analysis.
#[derive(Debug)]
pub enum LexerError {
    /// An unsupported character was encountered.
    ///
    /// Contains the character that caused the error.
    InvalidCharacter(char),

    /// An literal number exceeds the range of `i64` or `f64`.
    InvalidNumber,

    /// An operator was expected but not found.
    MissingOperator,

    /// Two or more consecutive operators were encountered.
    DuplicateOperator,

    /// The input contains an opening parenthesis without a matching closing parenthesis.
    UnclosedParenthesis,

    /// A closing parenthesis was encountered without a matching opening parenthesis.
    UnexpectedClosingParenthesis,

    /// An empty pair of parentheses was encountered.
    EmptyParenthesis,

    /// The end of input was reached unexpectedly.
    UnexpectedEndOfInput,

    /// An unexpected operator was encountered.
    UnexpectedOperator,
}

/// Tokenizes an input string into a sequence of [`Token`]s.
///
/// This is the first stage of the pipeline. The input does not need to be a
/// valid expression — only a valid sequence of tokens. `"1 +"` tokenizes
/// successfully; it is [`crate::parser::parse`] that rejects it. Whitespace between tokens
/// is ignored.
///
/// # Errors
///
/// Returns a [`LexerError`] if the input contains a character that cannot
/// begin a token — for example, [`LexerError::InvalidCharacter`] on
/// something like `$` or `@`.
///
/// # Examples
///
/// ```
/// use arithlib::{tokenize, Token};
///
/// # fn main() -> Result<(), arithlib::LexerError> {
/// let tokens = tokenize("1 + 2 * (3 + 4)")?;
/// assert_eq!(tokens, vec![
///     Token::Number(1),
///     Token::Plus,
///     Token::Number(2),
///     Token::Multiply,
///     Token::LeftParen,
///     Token::Number(3),
///     Token::Plus,
///     Token::Number(4),
///     Token::RightParen,
/// ]);
/// # Ok(())
/// # }
/// ```
pub fn tokenize(input: &str) -> Result<Vec<Token>, LexerError> {
    Lexer::new(input).tokenize()
}

fn is_operator(token: Option<&Token>) -> bool {
    matches!(
        token,
        Some(
            Token::Plus
                | Token::Minus
                | Token::Multiply
                | Token::Divide
                | Token::Modulo
                | Token::Exponent
        )
    )
}

fn is_operand(token: Option<&Token>) -> bool {
    matches!(token, Some(Token::Number(_) | Token::RightParen))
}

// Now you can use Err(/* for example */ LexerError::UnexpectedOperator).as_string() and don't kill me!
impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexerError::UnexpectedOperator => write!(f, "unexpected operator"),
            LexerError::InvalidCharacter(c) => write!(f, "unexpected character '{c}'"),
            LexerError::InvalidNumber => write!(f, "integer overflow occurred"),
            LexerError::MissingOperator => write!(f, "missing operator"),
            LexerError::DuplicateOperator => write!(f, "duplicate operators"),
            LexerError::UnclosedParenthesis => write!(f, "unclosed parenthesis"),
            LexerError::UnexpectedEndOfInput => write!(f, "reached eof"),
            LexerError::UnexpectedClosingParenthesis => write!(f, "unexpected closing parenthesis"),
            LexerError::EmptyParenthesis => write!(f, "empty parenthesis"),
        }
    }
}

/// This is a error type, so we should implement [`std::error::Error`] for it
impl std::error::Error for LexerError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: expect successful tokenization.
    fn tokens(input: &str) -> Vec<Token> {
        Result::unwrap(tokenize(input))
    }

    /// Helper: expect tokenization to fail.
    fn rejects(input: &str) {
        assert!(
            tokenize(input).is_err(),
            "Expected an error for input: {input:?}"
        );
    }

    // ==========================================
    // 1. BASIC INPUT
    // ==========================================

    #[test]
    fn empty_input() {
        assert_eq!(tokens(""), [] as [crate::token::Token; 0]);
        assert_eq!(tokens("     "), [] as [crate::token::Token; 0]);
        assert_eq!(tokens("\t\n"), [] as [crate::token::Token; 0]);
    }

    #[test]
    fn single_number() {
        assert_eq!(tokens("0"), vec![Token::Number(0)]);
        assert_eq!(tokens("1"), vec![Token::Number(1)]);
        assert_eq!(tokens("456"), vec![Token::Number(456)]);
    }

    #[test]
    fn multiple_digits() {
        assert_eq!(tokens("123456789"), vec![Token::Number(123_456_789)]);
    }

    // ==========================================
    // 2. OPERATORS
    // ==========================================

    #[test]
    fn individual_operators() {
        assert_eq!(
            tokens("1+2"),
            vec![Token::Number(1), Token::Plus, Token::Number(2)]
        );

        assert_eq!(
            tokens("1-2"),
            vec![Token::Number(1), Token::Minus, Token::Number(2)]
        );

        assert_eq!(
            tokens("1*2"),
            vec![Token::Number(1), Token::Multiply, Token::Number(2)]
        );

        assert_eq!(
            tokens("1/2"),
            vec![Token::Number(1), Token::Divide, Token::Number(2)]
        );
    }

    #[test]
    fn multiple_operators() {
        assert_eq!(
            tokens("1+2*3-4/5"),
            vec![
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::Multiply,
                Token::Number(3),
                Token::Minus,
                Token::Number(4),
                Token::Divide,
                Token::Number(5),
            ]
        );
    }

    // ==========================================
    // 3. WHITESPACE
    // ==========================================

    #[test]
    fn whitespace_between_tokens() {
        assert_eq!(
            tokens("1 + 2"),
            vec![Token::Number(1), Token::Plus, Token::Number(2)]
        );

        assert_eq!(
            tokens("  12   *   34  "),
            vec![Token::Number(12), Token::Multiply, Token::Number(34)]
        );
    }

    #[test]
    fn whitespace_inside_expression() {
        assert_eq!(
            tokens("1 +\n2 *\t3"),
            vec![
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::Multiply,
                Token::Number(3),
            ]
        );
    }

    // ==========================================
    // 4. PARENTHESES
    // ==========================================

    #[test]
    fn simple_parentheses() {
        assert_eq!(
            tokens("(123)"),
            vec![Token::LeftParen, Token::Number(123), Token::RightParen,]
        );
    }

    #[test]
    fn expression_inside_parentheses() {
        assert_eq!(
            tokens("(1+2)"),
            vec![
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
            ]
        );
    }

    #[test]
    fn nested_parentheses() {
        assert_eq!(
            tokens("((1+2)*3)"),
            vec![
                Token::LeftParen,
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
                Token::Multiply,
                Token::Number(3),
                Token::RightParen,
            ]
        );
    }

    #[test]
    fn parentheses_with_whitespace() {
        assert_eq!(
            tokens("( 1 + 2 )"),
            vec![
                Token::LeftParen,
                Token::Number(1),
                Token::Plus,
                Token::Number(2),
                Token::RightParen,
            ]
        );
    }
    #[test]
    fn adjacent_parentheses() {
        rejects("(1)(2)");
        rejects("1(2)");
        rejects("(1)2");
    }

    // commented out since the tokenizer shouldn't decide whether this is valid
    /*
    #[test]
    fn operators_with_whitespace() {
        // rejects("1 + + 2");
        rejects("1 * / 2");
        rejects("1 -  * 2");
    }
    */

    // ==========================================
    // 5. INTEGER BOUNDARIES
    // ==========================================

    #[test]
    fn maximum_i64() {
        assert_eq!(tokens("9223372036854775807"), vec![Token::Number(i64::MAX)]);
    }

    #[test]
    fn integer_overflow() {
        rejects("9223372036854775808");
    }

    // ==========================================
    // 6. INVALID CHARACTERS
    // ==========================================

    #[test]
    fn invalid_characters() {
        rejects("1+a");
        rejects("1@2");
        // Adding floating point numbers will invalidate this test
        // rejects("1.5");
        rejects("abc");
    }

    // ==========================================
    // 7. MISSING OPERATORS
    // ==========================================

    #[test]
    fn missing_operator() {
        rejects("12 34");
        rejects("1 2");
        rejects("1(2)");
        rejects("(1)2");
        rejects("1  (2)");
    }

    // ==========================================
    // 8. DUPLICATE OPERATORS
    // ==========================================

    #[test]
    fn duplicate_operators() {
        assert_eq!(
            tokens("1++2"),
            vec![Token::Number(1), Token::Plus, Token::Plus, Token::Number(2)]
        );
        assert_eq!(
            tokens("1--2"),
            vec![
                Token::Number(1),
                Token::Minus,
                Token::Minus,
                Token::Number(2)
            ]
        );
        assert_eq!(
            tokens("1**2"),
            vec![
                Token::Number(1),
                Token::Multiply,
                Token::Multiply,
                Token::Number(2)
            ]
        );
        assert_eq!(
            tokens("1//2"),
            vec![
                Token::Number(1),
                Token::Divide,
                Token::Divide,
                Token::Number(2)
            ]
        );
        assert_eq!(
            tokens("1+*2"),
            vec![
                Token::Number(1),
                Token::Plus,
                Token::Multiply,
                Token::Number(2)
            ]
        );
        assert_eq!(
            tokens("1/-2"),
            vec![
                Token::Number(1),
                Token::Divide,
                Token::Minus,
                Token::Number(2)
            ]
        );
    }

    // ==========================================
    // 9. PARENTHESES ERRORS
    // ==========================================

    #[test]
    fn unexpected_closing_parenthesis() {
        rejects(")");
        rejects("1+2)");
        rejects("((1+2)) )");
    }

    #[test]
    fn unclosed_parenthesis() {
        rejects("(1+2");
        rejects("((1+2)");
        rejects("1+(2*3");
    }

    #[test]
    fn empty_parentheses() {
        rejects("()");
        rejects("(   )");
        rejects("1+()");
        rejects("(())");
    }

    // ==========================================
    // 10. INCOMPLETE EXPRESSIONS
    // ==========================================

    #[test]
    fn trailing_operator() {
        rejects("1+");
        rejects("123-");
        rejects("456*");
        rejects("789/");
    }

    // commented out since tokenizer shouldn't decide for the operation being valid
    /*
    #[test]
    fn leading_operator() {
        rejects("*2");
        rejects("/3");
    }
    */

    #[test]
    fn operator_before_closing_parenthesis() {
        rejects("(1+)");
        rejects("(1*)");
        rejects("(1/ )");
    }

    // ==========================================
    // 11. FLOATING POINT NUMBERS HANDLING
    // ==========================================

    #[test]
    fn floating_point_numbers() {
        assert_eq!(tokens("12.34"), vec![Token::FloatingPoint(12.34)]);

        assert_eq!(tokens(".5"), vec![Token::FloatingPoint(0.5)]);

        assert_eq!(tokens("12."), vec![Token::FloatingPoint(12.0)]);

        assert_eq!(
            tokens("12. + .5"),
            vec![
                Token::FloatingPoint(12.0),
                Token::Plus,
                Token::FloatingPoint(0.5),
            ]
        );
    }

    #[test]
    fn invalid_floating_point_numbers() {
        rejects(".");
        rejects("12..34");
        rejects("12.3.4");
    }

    #[test]
    fn floating_point_edge_cases() {
        assert_eq!(tokens("0.0"), vec![Token::FloatingPoint(0.0)]);
        assert_eq!(tokens("0."), vec![Token::FloatingPoint(0.0)]);
        assert_eq!(tokens(".0"), vec![Token::FloatingPoint(0.0)]);
        assert_eq!(tokens("000.500"), vec![Token::FloatingPoint(0.5)]);
    }

    #[test]
    fn floating_point_expressions() {
        assert_eq!(
            tokens("1.5 + 2.5 * 3.0"),
            vec![
                Token::FloatingPoint(1.5),
                Token::Plus,
                Token::FloatingPoint(2.5),
                Token::Multiply,
                Token::FloatingPoint(3.0),
            ]
        );

        assert_eq!(
            tokens("(1.5 + .5) * 2."),
            vec![
                Token::LeftParen,
                Token::FloatingPoint(1.5),
                Token::Plus,
                Token::FloatingPoint(0.5),
                Token::RightParen,
                Token::Multiply,
                Token::FloatingPoint(2.0),
            ]
        );
    }

    #[test]
    fn malformed_numbers() {
        rejects("1.2.3");
        rejects("1..");
        rejects("..1");
        rejects("1...2");
        rejects("1.2..");
    }

    #[test]
    fn floating_point_whitespace() {
        assert_eq!(
            tokens("  .5   +   12.  "),
            vec![
                Token::FloatingPoint(0.5),
                Token::Plus,
                Token::FloatingPoint(12.0),
            ]
        );
    }

    #[test]
    fn mixed_numeric_types() {
        assert_eq!(
            tokens("9223372036854775807 + 0.5"),
            vec![
                Token::Number(i64::MAX),
                Token::Plus,
                Token::FloatingPoint(0.5),
            ]
        );
    }

    #[test]
    fn exponent_operator() {
        assert_eq!(
            tokens("2^3"),
            vec![Token::Number(2), Token::Exponent, Token::Number(3),]
        );
    }

    #[test]
    fn modulo_operator() {
        assert_eq!(
            tokens("10%3"),
            vec![Token::Number(10), Token::Modulo, Token::Number(3),]
        );
    }

    #[test]
    fn combined_new_operators() {
        assert_eq!(
            tokens("2^3%5"),
            vec![
                Token::Number(2),
                Token::Exponent,
                Token::Number(3),
                Token::Modulo,
                Token::Number(5),
            ]
        );
    }
}
