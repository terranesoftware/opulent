use std::{collections::{HashMap, hash_map::Entry}, mem::take};

use crate::parser::{Construct, Expression};

pub(super) fn flatten(
    chalice: &str,
    mut constructs: Vec<Construct>,
    functions: &mut Vec<Construct>,
    prefix: &str
) {
    let mut scope = HashMap::new();
    
    for construct in &mut constructs {
        let (name, symbol) = match construct {
            Construct::Function { name, .. } => {
                let relative = name.clone();
                let absolute = format!("{}::{}", prefix, name);

                *name = absolute.clone();
                
                (relative, absolute)
            },
            Construct::Import(path) => (path.last().unwrap().clone(), format!("{}::{}", chalice, path.join("::"))),
            _ => continue
        };

        match scope.entry(name) {
            Entry::Occupied(entry) => panic!("{} is declared or imported twice in {}", entry.key(), prefix),
            Entry::Vacant(entry) => _ = entry.insert(symbol)
        }
    }

    for mut construct in constructs {
        match &mut construct {
            Construct::Function { body, .. } => {
                rewrite(body, &scope);
                
                functions.push(construct);
            },
            Construct::Module { body, name } => flatten(chalice, take(body), functions, &format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}

fn expression(
    scope: &HashMap<String, String>,
    this: &mut Expression
) {
    match this {
        Expression::Binary { left, right, .. } => {
            expression(scope, left);
            expression(scope, right);
        },
        Expression::Call { arguments, name } => {
            let symbol = scope.get(name.as_str()).unwrap_or_else(|| panic!("{} is not in scope", name)).clone();
            *name = symbol;
            
            for argument in arguments {
                expression(scope, argument);
            }
        },
        _ => ()
    }
}

fn rewrite(
    body: &mut Vec<Construct>,
    scope: &HashMap<String, String>
) {
    for construct in body {
        match construct {
            Construct::Return(Some(value)) | Construct::Variable { value, .. } => expression(scope, value),
            _ => ()
        }
    }
}
