use crate::lexer::{Token, TokenKind};
use crate::ast::{Expr, ExprKind, BinOp};
use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    Token(TokenKind),
    Literal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError {
    pub expected: Expected,
    pub found: TokenKind,
    pub span: Span,
}

pub fn parse(mut tokens: &[Token]) -> Result<Expr, ParseError> {
    let ast = parse_additive(&mut tokens)?;
    expect_kind(&mut tokens, TokenKind::Eof)?;

    Ok(ast)
}

fn parse_primary(tokens: &mut &[Token]) -> Result<Expr, ParseError> {
    let Some((&token, rest)) = tokens.split_first() else {
        return Err(ParseError {
            expected: Expected::Literal,
            found: TokenKind::Eof,
            span: Span { start: 0, end: 0 },
        });
    };

    let kind = match token.kind {
        TokenKind::Int => ExprKind::Int,
        TokenKind::Float => ExprKind::Float,
        TokenKind::String => ExprKind::String,
        TokenKind::Char => ExprKind::Char,
        found => return Err(ParseError {
            expected: Expected::Literal,
            found,
            span: token.span,
        }),
    };

    *tokens = rest;
    Ok(Expr {
        kind,
        span: token.span
    })
}

fn parse_binary(
    tokens: &mut &[Token],
    sub_parser: fn(&mut &[Token]) -> Result<Expr, ParseError>,
    map_op: fn(TokenKind) -> Option<BinOp>,
) -> Result<Expr, ParseError> {
    let mut lhs = sub_parser(tokens)?;
    while let Some((&token, rest)) = tokens.split_first() {
        let Some(op) = map_op(token.kind) else {
            break;
        };

        *tokens = rest;
        let rhs = sub_parser(tokens)?;
        let span = lhs.span.merge(rhs.span);
        lhs = Expr {
            kind: ExprKind::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
            span,
        };
    }
    Ok(lhs)
}

fn parse_additive(tokens: &mut &[Token]) -> Result<Expr, ParseError> {
    parse_binary(tokens, parse_multiplicative, |kind| match kind {
        TokenKind::Plus => Some(BinOp::Add),
        TokenKind::Minus => Some(BinOp::Sub),
        _ => None,
    })
}

fn parse_multiplicative(tokens: &mut &[Token]) -> Result<Expr, ParseError> {
    parse_binary(tokens, parse_primary, |kind| match kind {
        TokenKind::Star => Some(BinOp::Mul),
        TokenKind::Slash => Some(BinOp::Div),
        _ => None,
    })
}

fn expect_kind(tokens: &mut &[Token], expected: TokenKind) -> Result<Token, ParseError> {
    let Some((&first, rest)) = tokens.split_first() else {
        return Err(ParseError {
            expected: Expected::Token(expected),
            found: TokenKind::Eof,
            span: Span { start: 0, end: 0 },
        });
    };

    if first.kind != expected {
        return Err(ParseError {
            expected: Expected::Token(expected),
            found: first.kind,
            span: first.span,
        });
    }

    *tokens = rest;
    Ok(first)
}