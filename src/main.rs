use std::process::ExitCode;

mod ast;
mod lexer;
mod parser;
mod typecheck;
mod codegen;
mod linker;
mod span;

fn main() -> ExitCode {
    let Some(filepath) = std::env::args_os().nth(1) else {
        eprintln!("filepath missed.");
        return ExitCode::FAILURE
    };

    let Some(filepath_str) = filepath.to_str() else {
        eprintln!("{}: error while making string from filepath", filepath.display());
        return ExitCode::FAILURE
    };

    let text = match std::fs::read_to_string(filepath_str) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{filepath_str}: {error}");
            return ExitCode::FAILURE
        }
    };
    
    let tokens = match lexer::lex(&text) {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("{filepath_str}: {error:?}");
            return ExitCode::FAILURE
        }
    };

    let ast = match parser::parse(&tokens) {
        Ok(ast) => ast,
        Err(error) => {
            eprintln!("{filepath_str}: {error:?}");
            return ExitCode::FAILURE
        }
    };

    let types = match typecheck::check_expr(&ast) {
        Ok(types) => types,
        Err(error) => {
            eprintln!("{filepath_str}: {error:?}");
            return ExitCode::FAILURE
        }
    };

    if let Err(error) = codegen::compile(&ast, &text, filepath_str) {
        eprintln!("{filepath_str}: {error:?}");
        return ExitCode::FAILURE;
    }

    println!("{ast:#?}");
    println!("{types:#?}");
    ExitCode::SUCCESS
}
