use inkwell::{context::Context, module::{Linkage, Module}, types::{BasicMetadataTypeEnum, BasicType}};

use crate::{generator::helpers::functions::r#type, resolver::Resolved};

pub(super) fn declarations<'ctx>(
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