use crate::ast::BinOp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    String,
    Char,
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