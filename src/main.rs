mod lexer;
mod tokens;
use crate::lexer::Lexer;
use crate::lexer::TokenResult;
use std::path::Path;
use std::process;

fn check_args() -> Vec<String> {
    let files: Vec<String> = std::env::args().skip(1).collect();

    if files.is_empty() {
        eprintln!("Error: expected file paths as arguments");
        process::exit(1);
    }

    for file in &files {
        let path = Path::new(file);

        if !path.exists() {
            eprintln!("Error: '{}' does not exists", file);
            process::exit(1);
        }

        if !path.is_file() {
            eprintln!("Error: '{}' is not a valid file", file);
            process::exit(1);
        }
    }

    files
}

fn main() {
    let files = check_args();

    for f in files {
        let mut lexer = match Lexer::new(&f) {
            Ok(lexer) => lexer,
            Err(err) => {
                eprintln!(
                    "Error: {:?} Cannot create lexer, file {:?} might not exist",
                    err, f
                );
                return;
            }
        };
        let mut token = lexer.next_token();
        while !lexer.is_eof() {
            println!("{}", TokenResult(token));
            token = lexer.next_token();
        }
        println!("Token: {}", TokenResult(token));
    }
}
