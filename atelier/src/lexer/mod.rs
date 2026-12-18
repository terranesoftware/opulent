mod helpers;

use std::{fs::read_to_string, io::Result, path::PathBuf};

use crate::lexer::helpers::tokenize;

#[derive(Debug, PartialEq)]
pub(super) enum Delimiter {
    Brace,
    Bracket,
    Parentheses
}

#[derive(Debug)]
pub(super) enum Token {
    Group {
        body: Vec<Token>,
        delimiter: Delimiter,
        // span: Span
    },
    Ident {
        content: String,
        // span: Span
    },
    Literal {
        content: String,
        // span: Span
    },
    Punct {
        char: char,
        spacing: Spacing,
        // span: Span
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Spacing {
    Alone,
    Joint
}

/* #[derive(Debug, Default)]
pub(super) struct Span {
    end: usize,
    line: usize,
    start: usize
} */

pub(super) fn lex(file: PathBuf) -> Result<Vec<Token>> {
    // This is pissing me off 
    // You should be allowed to write the equivalent of
    // `let mut file = read_to_string(file)?.chars().peekable();`
    // in opulent
    let file = read_to_string(file)?;
    let mut file = file.chars().peekable();
    
    Ok(tokenize(&mut file))
}