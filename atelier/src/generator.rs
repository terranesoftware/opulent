use inkwell::context::Context;

pub(super) fn generate() {
    let context = Context::create();
    
    let builder = context.create_builder();
    let module = context.create_module("helloworld");
    
    let i32 = context.i32_type();
    
    let add = module.add_function("add", i32.fn_type(&[
        i32.into(),
        i32.into()
    ], false), None);
    let main = module.add_function("main", i32.fn_type(&[], false), None);
    
    let block = context.append_basic_block(main, "");
    builder.position_at_end(block);
    let result = builder.build_call(add, &[
        i32.const_int(5, false).into(),
        i32.const_int(6, false).into()
    ], "").unwrap().try_as_basic_value().unwrap_basic();
    builder.build_return(Some(&result)).unwrap();
    
    let block = context.append_basic_block(add, "");
    builder.position_at_end(block);
    let (a, b) = (add.get_nth_param(0).unwrap().into_int_value(), add.get_nth_param(1).unwrap().into_int_value());
    let sum = builder.build_int_add(a, b, "").unwrap();
    builder.build_return(Some(&sum)).unwrap();

    module.verify().unwrap();
    println!("{}", module.print_to_string().to_string());
}