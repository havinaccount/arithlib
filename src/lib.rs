#![warn(missing_docs)]
#![warn(missing_debug_implementations)]
#![forbid(unsafe_code)]
#![warn(clippy::all)]
//! # arithlib
//! A lightweight arithmetic expression parser and evaluator written in Rust.
//!
//! `arithlib` converts arithmetic expressions into an Abstract Syntax Tree (AST) and evaluates them using a recursive descent parser and checked integer arithmetic.
//!
//! ## Features
//!
//! - Arithmetic operations: addition, subtraction, multiplication, and division.
//! - Parenthesized expressions.
//! - Operator precedence and left associativity.
//! - Recursive descent parsing.
//! - Abstract Syntax Tree (AST) representation.
//! - Checked arithmetic with overflow detection.
//! - Explicit error handling using Rust's `Result` and `Option`.
//! - No external dependencies.
//!
//! ## Documentation
//!
//! - [Usage](crate::docs::Usage): calling `calculate` and handling its result.
//! - [Syntax](crate::docs::Syntax): supported operators, precedence, and limitations.
//! - [Errors](crate::docs::Errors): understanding and handling failures.
//! - [Contributing](https://github.com/havinaccount/arithlib/blob/main/CONTRIBUTING.md): building, testing, and checking changes.
mod calculate;
#[allow(missing_docs)]
pub mod docs; // I need my grandma to access the docs
mod evaluator;
mod parser;
mod token;

pub use calculate::{CalculateError, calculate};
pub use evaluator::{EvaluationError, Value, evaluate};
pub use parser::{BinaryOp, Expr, ParserError, parse};
pub use token::{LexerError, Token, tokenize};
