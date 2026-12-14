use crate::lexer::Token;

#[derive(Debug)]
pub(super) enum Construct {
    Function(FunctionUsage),
    Variable(Field)
}

#[derive(Debug)]
pub(super) enum Declaration {
    Constant,
    Variable
}

// Used for parameters and variables, and eventually structure/enumeration fields
#[derive(Debug)]
pub(super) struct Field {
    declaration: Declaration,
    name: String,
    // Another pissy thing about Rust,
    // Zero ambiguity here, still forcing you to type r#type
    r#type: String
}

#[derive(Debug)]
pub(super) enum FunctionUsage {
    Call(Vec<String>),
    Definition {
        body: Vec<Construct>,
        name: String,
        parameters: Vec<Field>
    }
}

pub(super) fn parse(tokens: Vec<Token>) -> Vec<Construct> {
    let tree = Vec::new();

    tree
}