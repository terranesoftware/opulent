mod helpers;
use helpers::{flatten, signatures};

use crate::{parser::{Construct, Mutability}, resolver::helpers::bodies};

#[derive(Clone, Copy)]
pub(super) enum Numeric {
    Signed(u32),
    Unsigned(u32)
}

pub(super) enum Operand {
    Function {
        arguments: Vec<Operand>,
        index: usize
    },
    Literal {
        r#type: Numeric,
        value: String
    },
    // Primitive(Primitive),
    Variable(usize)
}

pub(super) struct Operation {
    // None if the value is reaped into nothing
    pub(super) assignment: Option<usize>,
    pub(super) value: Operand
}

/* pub(super) enum Primitive {
    Absent,
    String(String)
} */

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

pub(super) enum Type {
    Absent,
    // Never,
    Numeric(Numeric),
    // Pointer(Box<Type>),
    // String,
    // Sum(Vec<Type>)
}

pub(super) fn resolve(chalices: Vec<(Vec<Construct>, String)>) -> Vec<Resolved> {
    let mut functions = Vec::new();
    for (constructs, name) in chalices {
        flatten(constructs, &mut functions, name);
    }

    let (iterator, lookup, mut resolved) = signatures(functions);
    bodies(iterator, lookup, &mut resolved);
    
    resolved
}
