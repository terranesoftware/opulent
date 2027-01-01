use inkwell::{builder::Builder, context::Context, module::{Linkage, Module}};

pub(crate) fn entry<'ctx>(
    architecture: &str,
    builder: Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    name: String
) {
    let function = module.add_function("entry", context.void_type().fn_type(&[], false), Some(Linkage::External));
    let block = context.append_basic_block(function, "");
    builder.position_at_end(block);

    let main = module.get_function(&format!("{}::main", name)).unwrap();
    let code = builder.build_call(main, &[], "").unwrap().try_as_basic_value().basic().unwrap();

    // Replace with standard::exit later
    let (assembly, constraints, number) = match architecture {
        "aarch64" => ("svc #0", "{x8},{x0}", 94),
        "x86_64" => ("syscall", "{rax},{rdi}", 231),
        _ => unreachable!()
    };

    let i32 = context.i32_type();
    let ty = context.void_type().fn_type(&[i32.into(), i32.into()], false);
    let exit = context.create_inline_asm(ty, assembly.to_string(), constraints.to_string(), true, false, None, false);

    builder.build_indirect_call(ty, exit, &[i32.const_int(number, false).into(), code.into()], "").unwrap();
    builder.build_unreachable().unwrap();
}