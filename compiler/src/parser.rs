use crate::lexer::Token;

#[derive(Debug)]
pub(super) enum Construct {
    // Used for parameters and and eventually structure/enumeration fields
    Field {
        declaration: Declaration,
        name: String,
        // Another pissy thing about Rust,
        // Zero ambiguity here, still forcing you to type r#type
        r#type: String
    },
    Function(FunctionUsage),
    Variable {
        declaration: String,
        name: String,
        // Same thing as above
        r#type: String,
        value: String
    }
}

#[derive(Debug)]
pub(super) enum Declaration {
    Constant,
    Variable
}

#[derive(Debug)]
pub(super) enum FunctionUsage {
    Call(Vec<String>),
    Definition {
        body: Vec<Construct>,
        name: String,
        parameters: Vec<Construct>,
        // Same thing as above
        r#return: Option<String>
    }
}

pub(super) fn parse(tokens: Vec<Token>) -> Vec<Construct> {
    let tree = Vec::new();

    tree
}