use inkwell::context::Context;
use inkwell::targets::{
    Target,
    TargetMachine,
    InitializationConfig,
    RelocMode,
    CodeModel,
    FileType,
};
use inkwell::OptimizationLevel;
use crate::ast::{BinOp, Expr, ExprKind};
use crate::linker::link;
use std::path::Path;

const MAX_STRING_SIZE: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum ConstValue {
    Int(i64),
    Float(f64),
    String(String),
    Char(char),
}

pub fn compile(expr: &Expr, source: &str, filepath: &str) -> Result<(), String> {
    eval_const(expr, source)?;
    
    let context = Context::create();
    let module = context.create_module(filepath);
    Target::initialize_native(&InitializationConfig::default())?;

    let triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&triple).map_err(|error| error.to_string())?;
    let target_machine = target.create_target_machine(
        &triple,
        "generic",
        "",
        OptimizationLevel::Default,
        RelocMode::PIC,
        CodeModel::Default
    ).ok_or_else(|| "error while target machine creation".to_string())?;
    
    module.set_triple(&triple);
    let target_data = target_machine.get_target_data();
    let data_layout = target_data.get_data_layout();
    module.set_data_layout(&data_layout);

    let i32_type = context.i32_type();

    let main_fun = module.add_function("main", i32_type.fn_type(&[], false), None);
    let basic_block = context.append_basic_block(main_fun, "entry");
    let builder = context.create_builder();
    builder.position_at_end(basic_block);

    builder
        .build_return(Some(&i32_type.const_zero()))
        .map_err(|error| error.to_string())?;

    module.verify().map_err(|error| error.to_string())?;

    let object_path = Path::new(filepath).with_added_extension("o");
    target_machine.write_to_file(&module, FileType::Object, &object_path).map_err(|error| format!("{}: {}", object_path.display(), error.to_string()))?;

    link(&object_path, &Path::new(&object_path).with_added_extension("out"))?;

    println!("{}", triple.as_str().to_string_lossy());
    println!("{}", target.get_name().to_string_lossy());
    println!("{}", target.get_description().to_string_lossy());
    println!("{}", target_machine.get_cpu().to_string_lossy());

    Ok(())
}

fn eval_const(expr: &Expr, source: &str) -> Result<ConstValue, String> {
    return match &expr.kind {
        ExprKind::Int => Ok(
            ConstValue::Int(
                expr.span.slice(source).parse::<i64>()
                .map_err(|error| error.to_string())?
            )
        ),
        ExprKind::Float => Ok(
            ConstValue::Float(
                expr.span.slice(source).parse::<f64>()
                .map_err(|error| error.to_string())?
            )
        ),
        ExprKind::String => Ok(ConstValue::String(unescape_literal(expr.span.slice(source))?)),
        ExprKind::Char => {
            let s = unescape_literal(expr.span.slice(source))?;
            Ok(ConstValue::Char(s.chars().next().ok_or("empty char")?))
        },
        ExprKind::Binary {
            op,
            lhs,
            rhs,
        } => {
            let left = eval_const(lhs, source)?;
            let right = eval_const(rhs, source)?;

            match (left, right) {
                (ConstValue::Int(a), ConstValue::Int(b)) => {
                    let res = match op {
                        BinOp::Add => a.checked_add(b),
                        BinOp::Sub => a.checked_sub(b),
                        BinOp::Mul => a.checked_mul(b),
                        BinOp::Div => a.checked_div(b),
                    };
                    res.map(ConstValue::Int)
                        .ok_or_else(|| "integer overflow or division by zero".to_string())
                },
                (ConstValue::Float(a), ConstValue::Float(b)) => {
                    let res = match op {
                        BinOp::Add => a + b,
                        BinOp::Sub => a - b,
                        BinOp::Mul => a * b,
                        BinOp::Div => a / b,
                    };
                    Ok(ConstValue::Float(res))
                },
                (ConstValue::String(mut a), ConstValue::String(b)) if *op == BinOp::Add => {
                    if a.len().checked_add(b.len()).ok_or_else(|| "overflow".to_string())? > MAX_STRING_SIZE {
                        return Err("overflow. value > MAX_STRING_SIZE".to_string())
                    }
                    a.push_str(&b);
                    Ok(ConstValue::String(a))
                },
                (ConstValue::String(a), ConstValue::Int(b)) if *op == BinOp::Mul => {
                    let count = usize::try_from(b).map_err(|error| error.to_string())?;
                    if a.len().checked_mul(count).ok_or_else(|| "overflow".to_string())? > MAX_STRING_SIZE {
                        return Err("overflow. value > MAX_STRING_SIZE".to_string())
                    }
                    Ok(ConstValue::String(a.repeat(count)))
                },
                (l, r) => Err(format!("cannot apply {op:?} to {l:?} and {r:?}")),
            }
        },
    }
}

fn unescape_literal(raw: &str) -> Result<String, String> {
    let inner = &raw[1..raw.len() - 1]; // убираем открывающую и закрывающую кавычки
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();

    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }

        let esc = chars.next().ok_or("unexpected end of escape")?;
        match esc {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            other => return Err(format!("invalid escape: \\{other}")),
        }
    }

    Ok(out)
}

