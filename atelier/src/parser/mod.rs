mod helpers;

use std::path::Path;

use crate::{Error, lexer::Token, parser::helpers::{function, ident, import, module}};

#[derive(Debug)]
pub(super) enum Construct {
    Function {
        body: Vec<Construct>,
        export: bool,
        name: String,
        parameters: Vec<Field>,
        // See `Field`
        r#return: Option<String>
    },
    Import(Vec<String>),
    Module {
        body: Vec<Construct>,
        name: String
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
    pub(super) name: String,
    // Another pissy thing about Rust,
    // Zero ambiguity here, still forcing you to type r#type
    pub(super) r#type: String
}

#[derive(Debug)]
pub(super) enum Operation {
    Add
}

pub(super) fn parse(
    directory: &Path,
    tokens: Vec<Token>
) -> Result<Vec<Construct>, Error> {
    let mut tokens = tokens.into_iter().peekable();
    let mut tree = Vec::new();
    
    while tokens.peek().is_some() {
        match ident(&mut tokens).as_str() {
            "export" => match ident(&mut tokens).as_str() {
                "function" => tree.push(function(true, &mut tokens)),
                _ => panic!("Expected a function")
            },
            "function" => tree.push(function(false, &mut tokens)),
            "import" => tree.push(import(&mut tokens)),
            "module" => tree.push(module(directory, &mut tokens)?),
            // Could be refined to be more descriptive
            // (and will be added to later, since enumerations, modules, and structures are also top-level)
            _ => panic!("Expected a function")
        }
    }

    Ok(tree)
}