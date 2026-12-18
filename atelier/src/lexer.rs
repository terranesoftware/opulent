use std::{fs::read_to_string, io::Result, iter::Peekable, path::PathBuf, str::Chars};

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

fn comment(file: &mut Peekable<Chars<'_>>) {
    while let Some(char) = file.next() {
        if char == '\n' {
            break;
        }
    }
}

fn ident(file: &mut Peekable<Chars<'_>>) -> Token {
    let mut content = String::new();
    while let Some(char) = file.peek() {
        if !char.is_alphanumeric() {
            break;
        }

        content.push(file.next().unwrap());
    }

    Token::Ident {
        content,
        // span: Span::default()
    }
}

fn group(file: &mut Peekable<Chars<'_>>) -> Token {
    let open = file.next().unwrap();

    let body = tokenize(file);

    let delimiter = {
        let close = file.next().unwrap();
        match open {
            '{' => if close != '}' {
                panic!("Open delimiter doesn't match closing");
            }
            else {
                Delimiter::Brace
            }
            '[' => if close != ']' {
                panic!("Open delimiter doesn't match closing");
            }
            else {
                Delimiter::Bracket
            }
            '(' => if close != ')' {
                panic!("Open delimiter doesn't match closing");
            }
            else {
                Delimiter::Parentheses
            }
            _ => panic!("Not a delimiter")
        }
    };

    Token::Group {
        body,
        delimiter,
        // span: Span::default()
    }
}

fn numeric(file: &mut Peekable<Chars<'_>>) -> Token {
    let mut content = String::new();
    while let Some(char) = file.peek() {
        if !char.is_ascii_digit() {
            break;
        }

        content.push(file.next().unwrap());
    }

    Token::Literal {
        content,
        // span: Span::default()
    }
}

fn punct(file: &mut Peekable<Chars<'_>>) -> Token {
    let char = file.next().unwrap();
    let spacing = match file.peek() {
        Some(char) if char.is_ascii_punctuation() => Spacing::Joint,
        _ => Spacing::Alone
    };

    Token::Punct {
        char,
        spacing,
        // span: Span::default()
    }
}

fn string(file: &mut Peekable<Chars<'_>>) -> Token {
    let mut content = String::from(file.next().unwrap());
    while let Some(char) = file.next() {
        content.push(char);

        if char == '"' {
            break;
        }
    }

    Token::Literal {
        content,
        // span: Span::default()
    }
}

fn tokenize(file: &mut Peekable<Chars<'_>>) -> Vec<Token> {
    let mut tree = Vec::new();
    while let Some(char) = file.peek() {
        match char {
            '{' | '[' | '(' => tree.push(group(file)),
            '"' => tree.push(string(file)),
            // Doesn't check for both /, but doesn't matter for right now
            '/' => comment(file),
            '}' | ']' | ')' => break,
            char if char.is_whitespace() => whitespace(file),
            char if char.is_alphabetic() => tree.push(ident(file)),
            char if char.is_ascii_digit() => tree.push(numeric(file)),
            _ => tree.push(punct(file))
        }
    }

    tree
}

fn whitespace(file: &mut Peekable<Chars<'_>>) {
    while let Some(char) = file.peek() {
        if char.is_whitespace() {
            file.next();
        }
        else {
            break;
        }
    }
}