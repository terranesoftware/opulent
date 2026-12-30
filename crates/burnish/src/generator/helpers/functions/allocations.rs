use std::{collections::HashMap, iter::Enumerate};

use inkwell::{builder::Builder, context::Context, module::Module, values::FunctionValue};

use crate::{generator::helpers::functions::{Binding, r#type}, parser::Mutability, resolver::Resolved};

pub(super) fn allocations<'ctx>(
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: &Vec<Resolved>
) -> HashMap<usize, Binding<'ctx>> {
    let mut bindings = HashMap::new();
    
    for item in resolved {
        match item {
            Resolved::Function { locals: lt, parameters: pt, symbol, .. } => {
                let function = module.get_function(symbol).unwrap();
                let block = function.get_first_basic_block().unwrap();
                builder.position_at_end(block);
                
                let pt = pt.iter().map(|index| (*index, &resolved[*index])).enumerate();
                parameters(&mut bindings, builder, context, function, pt);
                
                let lt = lt.iter().map(|index| (*index, &resolved[*index]));
                locals(&mut bindings, builder, context, lt);
            }
            _ => ()
        }
    }

    bindings
}

fn locals<'ctx, 'item>(
    bindings: &mut HashMap<usize, Binding<'ctx>>,
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    this: impl Iterator<Item = (usize, &'item Resolved)>
) {
    for (index, item) in this {
        match item {
            Resolved::Field { mutability, r#type: this } => if matches!(mutability, Mutability::Variable) {
                let r#type = r#type(context, this);
                bindings.insert(index, Binding::Variable {
                    pointer: builder.build_alloca(r#type, "").unwrap(),
                    r#type
                });
            },
            _ => unreachable!()
        }
    }
}

fn parameters<'ctx, 'item>(
    bindings: &mut HashMap<usize, Binding<'ctx>>,
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    function: FunctionValue<'ctx>,
    this: Enumerate<impl Iterator<Item = (usize, &'item Resolved)>>
) {
    for (position, (index, item)) in this {
        match item {
            Resolved::Field { mutability, r#type: this } => match mutability {
                Mutability::Constant => _ = bindings.insert(index, Binding::Constant(function.get_nth_param(position as u32).unwrap())),
                Mutability::Variable => {
                    let r#type = r#type(context, this);
                    let pointer = builder.build_alloca(r#type, "").unwrap();
                    builder.build_store(pointer, function.get_nth_param(position as u32).unwrap()).unwrap();

                    bindings.insert(index, Binding::Variable {
                        pointer,
                        r#type
                    });
                }
            },
            _ => unreachable!()
        }
    }
}