pub(super) enum Delimiter {
    Brace,
    Bracket,
    Parentheses
}

pub(super) enum Token {
    Group {
        body: Vec<Token>,
        delimiter: Delimiter,
        span: Span
    },
    Ident {
        content: String,
        span: Span
    },
    Literal {
        content: String,
        span: Span
    },
    Punct {
        char: char,
        spacing: Spacing,
        span: Span
    }
}

pub(super) enum Spacing {
    Alone,
    Joint
}

pub(super) struct Span {
    end: usize,
    line: usize,
    start: usize
}

pub(super) fn lex(file: &str) -> Vec<Token> {
    let tree = Vec::new();

    tree
}