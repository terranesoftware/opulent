use crate::parser::Construct;

pub(super) fn flatten(
    constructs: Vec<Construct>,
    functions: &mut Vec<Construct>,
    prefix: &str
) {
    for construct in constructs {
        match construct {
            Construct::Function { body, export, name, parameters, r#return } => functions.push(Construct::Function {
                body,
                export,
                name: format!("{}::{}", prefix, name),
                parameters,
                r#return
            }),
            Construct::Module { body, name } => flatten(body, functions, &format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}