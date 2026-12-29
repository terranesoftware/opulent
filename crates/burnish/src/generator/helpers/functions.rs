use std::num::NonZeroU32;

use inkwell::{builder::Builder, context::Context, module::{Linkage, Module}, types::{BasicMetadataTypeEnum, BasicType, BasicTypeEnum}};

use crate::resolver::{Resolved, Type};

// Function Body
fn fb<'ctx>(
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>,
    target: &str
) {
    todo!()
}

// Function Declaration
fn fd<'ctx>(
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
                module.add_function(symbol, ty, linkage);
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
    fd(context, module, &resolved);
    fb(builder, context, module, resolved, target);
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