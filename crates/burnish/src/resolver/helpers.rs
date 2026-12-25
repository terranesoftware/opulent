use std::{collections::HashSet, mem::take};

use crate::parser::Construct;

pub(super) fn flatten(
    constructs: Vec<Construct>,
    functions: &mut Vec<Construct>,
    prefix: &str
) {
    let mut names = HashSet::new();

    for mut construct in constructs {
        match &mut construct {
            Construct::Function { name, .. } => {
                if !names.insert(name.clone()) {
                    panic!("{} is declared twice in {}", name, prefix);
                }
                *name = format!("{}::{}", prefix, name);

                functions.push(construct);
            },
            Construct::Module { body, name } => flatten(take(body), functions, &format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}