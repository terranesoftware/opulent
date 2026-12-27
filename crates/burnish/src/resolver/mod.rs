mod helpers;
use helpers::flatten;

use crate::parser::{Construct, Mutability};

// note: Type always goes on the *container* not the *value*
enum Declaration {
    Function {
        body: Vec<Declaration>,
        parameters: Vec<Type>,
        r#return: Type,
        symbol: String
    },
    Variable {
        mutability: Mutability,
        r#type: Type
    }
}

enum Operation {
    Assign {
        index: usize, // Variable
        value: Box<Operation>,
    },
    Call {
        arguments: Vec<Operation>,
        index: usize // Function
    },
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
) -> Vec<Construct> {
    let mut functions = Vec::new();
    flatten(constructs, &mut functions, chalice);

    functions
}
