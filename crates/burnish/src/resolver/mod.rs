mod helpers;
use helpers::{flatten, signatures};

use crate::{parser::{Construct, Mutability}, resolver::helpers::bodies};

pub(super) struct Assignment {
    // None if the value is reaped into nothing
    pub(super) assignee: Option<usize>,
    pub(super) value: Value
}

pub(super) enum Intrinsic {
    Operation(Operation),
    Primitive(Primitive),
    Process(Process)
}

#[derive(Clone, Copy)]
pub(super) enum Numeric {
    Signed(u32),
    Unsigned(u32)
}

pub(super) enum Operation {
    Add(Box<(Value, Value)>)
}

pub(super) enum Primitive {
    Absent,
    String(String)
}

pub(super) enum Process {
    Exit(Box<Value>)
}

// note: Type always goes on the *container* not the *value*
pub(super) enum Resolved {
    Field {
        mutability: Mutability,
        r#type: Type
    },
    Function {
        body: Vec<Assignment>,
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
    // Sum(Vec<Type>)
}

pub(super) enum Value {
    Function {
        arguments: Vec<Value>,
        index: usize
    },
    Intrinsic(Intrinsic),
    Literal {
        r#type: Numeric,
        value: String
    },
    Variable(usize)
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
