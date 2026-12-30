use std::{collections::HashMap, iter::Enumerate, num::NonZeroU32};

use inkwell::{builder::Builder, context::Context, module::{Linkage, Module}, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum}, values::{BasicValueEnum, FunctionValue, PointerValue}};

use crate::{parser::Mutability, resolver::{Resolved, Type}};

enum Binding<'ctx> {
    Constant(BasicValueEnum<'ctx>),
    Variable {
        pointer: PointerValue<'ctx>,
        r#type: BasicTypeEnum<'ctx>
    }
}

fn allocation<'ctx>(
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

fn body<'ctx>(
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>,
    target: &str
) {
    todo!()
}

fn declaration<'ctx>(
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: &Vec<Resolved>
) {
    for item in resolved {
        match item {
            Resolved::Function { export, parameters, r#return, symbol, .. } => {
                let parameters: Vec<BasicMetadataTypeEnum<'_>> = parameters.iter().map(|index| {
                    let parameter = &resolved[*index];

                    match parameter {
                        Resolved::Field { r#type: this, .. } => r#type(context, this).into(),
                        _ => unreachable!()
                    }
                }).collect();
                
                let ty = r#type(context, r#return).fn_type(&parameters, false);
                
                let linkage = if *export {
                    Some(Linkage::External)
                }
                else {
                    Some(Linkage::Internal)
                };
                
                let function = module.add_function(symbol, ty, linkage);
                context.append_basic_block(function, "");
            },
            _ => ()
        }
    }
}

pub(crate) fn functions<'ctx>(
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>,
    target: &str
) {
    declaration(context, module, &resolved);
    let bindings = allocation(&builder, context, module, &resolved);
    body(builder, context, module, resolved, target);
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

fn r#type<'ctx>(
    context: &'ctx Context,
    this: &Type
) -> BasicTypeEnum<'ctx> {
    match this {
        // Inkwell handles all the generation, so this is actually cleaner than using `void`
        Type::Absent => context.struct_type(&[], false).as_basic_type_enum(),
        Type::Signed(bits) => context.custom_width_int_type(unsafe { NonZeroU32::new_unchecked(*bits) }).unwrap().as_basic_type_enum()
    }
}