use crate::lexer::Token;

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
    r#type: String
}

#[derive(Debug)]
pub(super) enum Operation {
    Add
}

pub(super) fn parse(tokens: Vec<Token>) -> Vec<Construct> {
    let tree = Vec::new();

    tree
}