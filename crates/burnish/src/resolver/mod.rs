mod helpers;
use helpers::{flatten, signatures};

use crate::parser::{Construct, Mutability};

// note: Type always goes on the *container* not the *value*
pub(super) enum Resolved {
    Field {
        mutability: Mutability,
        r#type: Type
    },
    Function {
        body: Vec<Operation>,
        export: bool,
        parameters: Vec<usize>,
        r#return: Type,
        symbol: String
    }
}

enum Operand {
    Literal(String),
    Use(usize)
}

enum Operation {
    // Things like assigning a value to a variable, `break`, or `return`
    Assign {
        index: usize,
        value: Operand,
    },
    // Things like calling a function, `continue`, or using a variable's current value
    Use(usize)
}

enum Type {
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

    let (lookup, resolved) = signatures(functions);
    
    resolved
}
