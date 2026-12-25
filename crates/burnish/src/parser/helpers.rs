use std::{iter::Peekable, path::Path, vec::IntoIter};

use crate::{Error, lex, lexer::{Delimiter, Spacing, Token}, parser::{Construct, Declaration, Expression, Field, Operation, parse}};

pub(super) fn arguments(tokens: Vec<Token>) -> Vec<Expression> {
    let mut tokens = tokens.into_iter().peekable();
    let mut arguments = Vec::new();

    while tokens.peek().is_some() {
        arguments.push(expression(&mut tokens));

        match tokens.next() {
            Some(Token::Punct { char: ',', spacing: Spacing::Alone, .. }) => (),
            None => (),
            _ => panic!("Expected a comma")
        }
    }

    arguments
}

pub(super) fn body(tokens: Vec<Token>) -> Vec<Construct> {
    let mut tokens = tokens.into_iter().peekable();
    let mut body = Vec::new();

    while tokens.peek().is_some() {
        let statement = match tokens.peek() {
            Some(Token::Ident { content, .. }) => match content.as_str() {
                "constant" => variable(Declaration::Constant, &mut tokens),
                "return" => r#return(&mut tokens),
                "variable" => variable(Declaration::Variable, &mut tokens),
                _ => Construct::Expression(expression(&mut tokens)) 
            },
            _ => Construct::Expression(expression(&mut tokens))
        };
        body.push(statement);

        punct(';', Spacing::Alone, &mut tokens);
    }

    body
}

pub(super) fn expression(tokens: &mut Peekable<IntoIter<Token>>) -> Expression {
    let left = operand(tokens);

    match tokens.peek() {
        Some(Token::Punct { char: '+', .. }) => {
            punct('+', Spacing::Alone, tokens);

            Expression::Binary {
                left: Box::new(left),
                right: Box::new(expression(tokens)),
                operation: Operation::Add
            }
        },
        _ => left
    }
}

pub(super) fn field(tokens: &mut Peekable<IntoIter<Token>>) -> Field {
    let declaration = match ident(tokens).as_str() {
        "constant" => Declaration::Constant,
        "variable" => Declaration::Variable,
        _ => panic!("Expected declaration")
    };
    
    let name = ident(tokens);

    punct(':', Spacing::Alone, tokens);
    let r#type = ident(tokens);

    Field {
        declaration,
        name,
        r#type
    }
}

pub(super) fn function(
    export: bool,
    tokens: &mut Peekable<IntoIter<Token>>
) -> Construct {
    let name = ident(tokens);
    
    let parameters = parameters(group(Delimiter::Parentheses, tokens));
    
    let r#return = match tokens.peek() {
        Some(Token::Punct { char: '-', .. }) => {
            punct('-', Spacing::Joint, tokens);
            punct('>', Spacing::Alone, tokens);

            Some(ident(tokens))
        },
        _ => None
    };

    let body = body(group(Delimiter::Brace, tokens));

    Construct::Function {
        body,
        export,
        name,
        parameters,
        r#return
    }
}

pub(super) fn group(
    expected: Delimiter,
    tokens: &mut Peekable<IntoIter<Token>>
) -> Vec<Token> {
    match tokens.next() {
        Some(Token::Group { body, delimiter, .. }) => {
            if delimiter != expected {
                panic!("Expected {:#?}", expected);
            }
            
            body
        },
        _ => panic!("Expected a group")
    }
}

pub(super) fn ident(tokens: &mut Peekable<IntoIter<Token>>) -> String {
    match tokens.next() {
        Some(Token::Ident { content, .. }) => content,
        _ => panic!("Expected an identifier")
    }
}

pub(super) fn import(tokens: &mut Peekable<IntoIter<Token>>) -> Construct {
    let path = path(tokens);
    punct(';', Spacing::Alone, tokens);

    Construct::Import(path)
}

fn literal(tokens: &mut Peekable<IntoIter<Token>>) -> String {
    match tokens.next() {
        Some(Token::Literal { content }) => content,
        _ => panic!("Expected a literal")
    }
}

pub(super) fn module(
    directory: &Path,
    tokens: &mut Peekable<IntoIter<Token>>
) -> Result<Construct, Error> {
    let name = ident(tokens);
    punct(';', Spacing::Alone, tokens);

    let file = directory.join(format!("{}.op", name));
    let folder = directory.join(&name);
    if file.is_file() && folder.is_dir() {
        panic!("Module {} has both {}.op and {}/", name, name, name);
    }

    let path = if file.is_file() {
        file
    }
    else {
        folder.join("root.op")
    };
    
    let tokens = lex(path)?;
    let body = parse(&folder, tokens)?;

    Ok(Construct::Module {
        body,
        name
    })
}

pub(super) fn operand(tokens: &mut Peekable<IntoIter<Token>>) -> Expression {
    match tokens.peek() {
        Some(Token::Ident { .. }) => {
            let name = path(tokens).join("::");

            match tokens.peek() {
                Some(Token::Group { delimiter: Delimiter::Parentheses, .. }) => Expression::Call {
                    arguments: arguments(group(Delimiter::Parentheses, tokens)),
                    name
                },
                _ => Expression::Name(name)
            }
        },
        _ => Expression::Literal(literal(tokens))
    }
}

pub(super) fn parameters(tokens: Vec<Token>) -> Vec<Field> {
    let mut tokens = tokens.into_iter().peekable();
    let mut parameters = Vec::new();

    while tokens.peek().is_some() {
        parameters.push(field(&mut tokens));

        match tokens.next() {
            Some(Token::Punct { char: ',', spacing: Spacing::Alone, .. }) => (),
            None => (),
            _ => panic!("Expected a comma")
        }
    }

    parameters
}

pub(super) fn path(tokens: &mut Peekable<IntoIter<Token>>) -> Vec<String> {
    let mut path = vec![ident(tokens)];
    while let Some(Token::Punct { char: ':', .. }) = tokens.peek() {
        punct(':', Spacing::Joint, tokens);
        punct(':', Spacing::Alone, tokens);
        path.push(ident(tokens));
    }

    path
}

pub(super) fn punct(
    expected: char,
    spacing: Spacing,
    tokens: &mut Peekable<IntoIter<Token>>
) {
    match tokens.next() {
        Some(Token::Punct { char, spacing: actual, .. }) if char == expected && actual == spacing => (),
        _ => panic!("Expected {}", expected)
    }
}

pub(super) fn r#return(tokens: &mut Peekable<IntoIter<Token>>) -> Construct {
    tokens.next();
    let value = match tokens.peek() {
        Some(Token::Punct { char: ';', .. }) => None,
        _ => Some(expression(tokens))
    };

    Construct::Return(value)
}

pub(super) fn variable(
    declaration: Declaration,
    tokens: &mut Peekable<IntoIter<Token>>
) -> Construct {
    tokens.next();
    let name = ident(tokens);

    let r#type = match tokens.peek() {
        Some(Token::Punct { char: ':', .. }) => {
            punct(':', Spacing::Alone, tokens);

            Some(ident(tokens))
        },
        _ => None
    };

    punct('=', Spacing::Alone, tokens);

    let value = expression(tokens);

    Construct::Variable {
        declaration,
        name,
        r#type,
        value
    }
}