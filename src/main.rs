use std::process::ExitCode;

mod ast;
mod lexer;
mod parser;
mod typecheck;
mod span;

fn main() -> ExitCode {
    let Some(filepath) = std::env::args_os().nth(1) else {
        eprintln!("filepath missed.");
        return ExitCode::FAILURE;
    };

    let text = match std::fs::read_to_string(&filepath) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{}: {error}", filepath.display());
            return ExitCode::FAILURE;
        }
    };
    
    let tokens = match lexer::lex(&text) {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("{}: {error:?}", filepath.display());
            return ExitCode::FAILURE;
        }
    };

    let ast = match parser::parse(&tokens) {
        Ok(ast) => ast,
        Err(error) => {
            eprintln!("{}: {error:?}", filepath.display());
            return ExitCode::FAILURE;
        }
    };

    let types = match typecheck::check_expr(&ast) {
        Ok(types) => types,
        Err(error) => {
            eprintln!("{}: {error:?}", filepath.display());
            return ExitCode::FAILURE;
        }
    };

    println!("{ast:#?}");
    println!("{types:#?}");
    return ExitCode::SUCCESS;
}
