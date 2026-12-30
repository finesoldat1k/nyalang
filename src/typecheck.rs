use crate::ast::{BinOp, Expr, ExprKind};
use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    String,
    Char,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeError {
    pub op: BinOp,
    pub lhs: Type,
    pub rhs: Type,
    pub span: Span,
}

pub fn check_expr(expr: &Expr) -> Result<Type, TypeError> {
    match &expr.kind {
        ExprKind::Int => Ok(Type::Int),
        ExprKind::Float => Ok(Type::Float),
        ExprKind::String => Ok(Type::String),
        ExprKind::Char => Ok(Type::Char),
        ExprKind::Binary {
            op,
            lhs,
            rhs,
        } => {
            let lhs_type = check_expr(lhs)?;
            let rhs_type = check_expr(rhs)?;
            let Some(result_type) = binary_type(*op, lhs_type, rhs_type) else {
                return Err(TypeError {
                    op: *op,
                    lhs: lhs_type,
                    rhs: rhs_type,
                    span: expr.span,
                })
            };

            return Ok(result_type)
        },
    }
}

pub fn binary_type(op: BinOp, lhs: Type, rhs: Type) -> Option<Type> {
    match (op, lhs, rhs) {
        (
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div,
            Type::Int,
            Type::Int,
        ) => Some(Type::Int),
        (
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div,
            Type::Float,
            Type::Float,
        ) => Some(Type::Float),
        (
            BinOp::Add,
            Type::String,
            Type::String,
        ) => Some(Type::String),
        (
            BinOp::Mul,
            Type::String,
            Type::Int,
        ) => Some(Type::String),
        _ => None,
    }
}