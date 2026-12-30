mod helpers;
use helpers::{flatten, signatures};

use crate::{parser::{Construct, Mutability}, resolver::helpers::bodies};

// note: Type always goes on the *container* not the *value*
pub(super) enum Resolved {
    Field {
        mutability: Mutability,
        r#type: Type
    },
    Function {
        body: Vec<Operation>,
        export: bool,
        locals: Vec<usize>,
        parameters: Vec<usize>,
        r#return: Type,
        symbol: String
    }
}

pub(super) enum Operand {
    Function {
        // Again, None if the type is `absent`
        arguments: Vec<Option<Operand>>,
        index: usize
    },
    Literal(String),
    Variable(usize)
}

pub(super) struct Operation {
    // None if the value is reaped into nothing
    pub(super) assignment: Option<usize>,
    // None if the type is `absent`
    pub(super) value: Option<Operand>
}

pub(super) enum Type {
    Absent,
    // Never,
    // Pointer(Box<Type>),
    Signed(u32),
    // Sum(Vec<Type>),
    // Unsigned(u32)
}

pub(super) fn resolve(
    constructs: Vec<Construct>,
    chalice: &str
) -> Vec<Resolved> {
    let mut functions = Vec::new();
    flatten(constructs, &mut functions, chalice);

    let (iterator, lookup, mut resolved) = signatures(functions);
    bodies(iterator, lookup, &mut resolved);
    
    resolved
}
