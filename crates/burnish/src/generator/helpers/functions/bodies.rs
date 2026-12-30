use std::collections::{HashMap, hash_map::Entry};

use inkwell::{builder::Builder, context::Context, module::Module, values::BasicValue};

use crate::{generator::helpers::functions::{Binding, jump}, resolver::{Operation, Resolved}};

pub(super) fn bodies<'ctx>(
    mut bindings: HashMap<usize, Binding<'ctx>>,
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>
) {
    for (index, item) in resolved.into_iter().enumerate() {
        match item {
            Resolved::Function { body, symbol, .. } => {
                jump(&builder, module, &symbol);
                
                for Operation { assignment, value } in body {
                    if let Some(assignee) = assignment {
                        // Placeholder
                        let value = context.const_struct(&[], false).as_basic_value_enum();

                        if assignee == index {
                            builder.build_return(Some(&value)).unwrap();
                        }
                        else {
                            match bindings.entry(assignee) {
                                Entry::Occupied(entry) => match entry.get() {
                                    Binding::Variable { pointer, .. } => _ = builder.build_store(*pointer, value).unwrap(),
                                    // I think we need to do this, right? Its not checked in the resolver yet
                                    _ => panic!("Attempting to assign to a constant")
                                },
                                Entry::Vacant(entry) => _ = entry.insert(Binding::Constant(value))
                            }
                        }
                    }
                }
            }
            _ => ()
        }
    }
}