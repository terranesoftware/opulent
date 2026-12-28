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

pub(super) fn translate(r#type: Option<String>) -> Type {
    match r#type {
        Some(r#type) => if let Some(bits) = r#type.strip_prefix("signed") {
            if bits.is_empty() {
                // Platform pointer size, `signed`, hardcoded right now
                Type::Signed(64)
            }
            else {
                let bits: u32 = bits.parse().expect("signed must be suffixed with digits");
                if bits == 0 {
                    panic!("Cannot have an integer width of 0 bits");
                }
                else if bits > 8388608 {
                    panic!("LLVM only supports an integer bit width of up to 8388608");
                }
                
                Type::Signed(bits)
            }
        }
        else {
            panic!("{} is not a type", r#type);
        },
        None => Type::Absent
    }
}