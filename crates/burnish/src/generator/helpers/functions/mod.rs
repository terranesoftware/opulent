mod allocations;
use allocations::allocations;

mod bodies;
use bodies::bodies;

mod declarations;
use declarations::declarations;

use std::num::NonZeroU32;

use inkwell::{builder::Builder, context::Context, module::Module, types::{BasicType, BasicTypeEnum}, values::{BasicValueEnum, FunctionValue, PointerValue}};

use crate::resolver::{Numeric, Resolved, Type};

enum Binding<'ctx> {
    Constant(BasicValueEnum<'ctx>),
    Variable {
        pointer: PointerValue<'ctx>,
        r#type: BasicTypeEnum<'ctx>
    }
}

pub(crate) fn functions<'ctx>(
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>,
) {
    declarations(context, module, &resolved);
    let bindings = allocations(&builder, context, module, &resolved);
    bodies(bindings, builder, context, module, resolved);
}

fn jump<'ctx>(
    builder: &Builder<'ctx>,
    module: &Module<'ctx>,
    symbol: &String
) -> FunctionValue<'ctx> {
    let function = module.get_function(symbol).unwrap();
    let block = function.get_first_basic_block().unwrap();
    builder.position_at_end(block);

    function
}

fn r#type<'ctx>(
    context: &'ctx Context,
    this: &Type
) -> BasicTypeEnum<'ctx> {
    match this {
        // Inkwell handles all the generation, so this is actually cleaner than using `void`
        Type::Absent => context.struct_type(&[], false).as_basic_type_enum(),
        Type::Numeric(numeric) => match numeric {
            Numeric::Signed(bits) | Numeric::Unsigned(bits) => context.custom_width_int_type(unsafe {
                NonZeroU32::new_unchecked(*bits)
            }).unwrap().as_basic_type_enum()
        }
    }
}