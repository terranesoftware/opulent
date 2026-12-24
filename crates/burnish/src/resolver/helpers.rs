use std::collections::HashMap;

use crate::parser::Construct;

pub(super) fn flatten(
    constructs: Vec<Construct>,
    functions: &mut Vec<Construct>,
    imports: &mut HashMap<String, HashMap<String, String>>,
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
            Construct::Import(path) => {
                imports.entry(prefix.to_string()).or_default().insert(path.last().unwrap().clone(), path.join("::"));
            },
            Construct::Module { body, name } => flatten(body, functions, imports, &format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}
