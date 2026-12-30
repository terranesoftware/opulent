use std::collections::HashMap;

use crate::{generator::helpers::functions::Binding, resolver::{Operation, Resolved}};

pub(super) fn bodies<'ctx>(
    bindings: HashMap<usize, Binding<'ctx>>,
    resolved: Vec<Resolved>
) {
    for item in resolved {
        match item {
            Resolved::Function { body, symbol, .. } => {
                for Operation { assignment, value } in body {
                    
                }
            }
            _ => ()
        }
    }
}