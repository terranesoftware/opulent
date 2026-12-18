use std::{iter::Peekable, vec::IntoIter};

use crate::lexer::{Delimiter, Spacing, Token};

#[derive(Debug)]
pub(super) enum Construct {
    Function {
        body: Vec<Construct>,
        name: String,
        parameters: Vec<Field>,
        // See `Field`
        r#return: Option<String>
    },
    Return(Option<Expression>),
    Variable {
        declaration: Declaration,
        name: String,
        // See `Field`
        r#type: Option<String>,
        value: Expression
    }
}

#[derive(Debug)]
pub(super) enum Declaration {
    Constant,
    Variable
}

#[derive(Debug)]
pub(super) enum Expression {
    Binary {
        // Another thing that's pissy:
        // Fixed-sized enums
        // Add a variable-sized enum option (similar to an attribute like Rust has)
        left: Box<Expression>,
        right: Box<Expression>,
        operation: Operation
    },
    Call {
        arguments: Vec<Expression>,
        name: String
    },
    Literal(String),
    Name(String),
}

// Used for parameters and and eventually structure/enumeration fields
#[derive(Debug)]
pub(super) struct Field {
    declaration: Declaration,
    name: String,
    // Another pissy thing about Rust,
    // Zero ambiguity here, still forcing you to type r#type
    pub(super) r#type: String
}

#[derive(Debug)]
pub(super) enum Operation {
    Add
}

fn arguments(tokens: Vec<Token>) -> Vec<Expression> {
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

fn body(tokens: Vec<Token>) -> Vec<Construct> {
    let mut tokens = tokens.into_iter().peekable();
    let mut body = Vec::new();

    while tokens.peek().is_some() {
        let statement = match ident(&mut tokens).as_str() {
            "constant" => variable(Declaration::Constant, &mut tokens),
            "return" => r#return(&mut tokens),
            "variable" => variable(Declaration::Variable, &mut tokens),
            _ => panic!("Expected a statement")
        };
        body.push(statement);

        punct(';', Spacing::Alone, &mut tokens);
    }

    body
}

fn expression(tokens: &mut Peekable<IntoIter<Token>>) -> Expression {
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

fn field(tokens: &mut Peekable<IntoIter<Token>>) -> Field {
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

fn function(tokens: &mut Peekable<IntoIter<Token>>) -> Construct {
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
        name,
        parameters,
        r#return
    }
}

fn group(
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

fn ident(tokens: &mut Peekable<IntoIter<Token>>) -> String {
    match tokens.next() {
        Some(Token::Ident { content, .. }) => content,
        _ => panic!("Expected an identifier")
    }
}

fn operand(tokens: &mut Peekable<IntoIter<Token>>) -> Expression {
    match tokens.next() {
        Some(Token::Ident { content: name, .. }) => match tokens.peek() {
            Some(Token::Group { delimiter: Delimiter::Parentheses, .. }) => Expression::Call {
                arguments: arguments(group(Delimiter::Parentheses, tokens)),
                name 
            },
            _ => Expression::Name(name)
        },
        Some(Token::Literal { content, .. }) => Expression::Literal(content),
        _ => panic!("Expected an operand")
    }
}

fn parameters(tokens: Vec<Token>) -> Vec<Field> {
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

pub(super) fn parse(tokens: Vec<Token>) -> Vec<Construct> {
    let mut tokens = tokens.into_iter().peekable();
    let mut tree = Vec::new();
    
    while tokens.peek().is_some() {
        match ident(&mut tokens).as_str() {
            "function" => tree.push(function(&mut tokens)),
            // Could be refined to be more descriptive
            // (and will be added to later, since enumerations, modules, and structures are also top-level)
            _ => panic!("Expected a function")
        }
    }

    tree
}

fn punct(
    expected: char,
    spacing: Spacing,
    tokens: &mut Peekable<IntoIter<Token>>
) {
    match tokens.next() {
        Some(Token::Punct { char, spacing: actual, .. }) if char == expected && actual == spacing => (),
        _ => panic!("Expected {}", expected)
    }
}

fn r#return(tokens: &mut Peekable<IntoIter<Token>>) -> Construct {
    let value = match tokens.peek() {
        Some(Token::Punct { char: ';', .. }) => None,
        _ => Some(expression(tokens))
    };

    Construct::Return(value)
}

fn variable(
    declaration: Declaration,
    tokens: &mut Peekable<IntoIter<Token>>
) -> Construct {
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