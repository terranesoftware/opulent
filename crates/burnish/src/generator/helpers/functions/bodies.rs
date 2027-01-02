use std::collections::{HashMap, hash_map::Entry};

use inkwell::{builder::Builder, context::Context, module::Module, types::StringRadix, values::{BasicMetadataValueEnum, BasicValue, BasicValueEnum}};

use crate::{generator::helpers::functions::{Binding, jump, r#type}, resolver::{Assignment, Intrinsic, Operation, Primitive, Process, Resolved, Type, Value}};

pub(super) fn bodies<'ctx>(
    mut bindings: HashMap<usize, Binding<'ctx>>,
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: Vec<Resolved>
) {
    for (index, item) in resolved.iter().enumerate() {
        match item {
            Resolved::Function { body, symbol, .. } => {
                jump(&builder, module, symbol);
                
                for Assignment { assignee, value } in body {
                    let value = operand(&bindings, &builder, context, module, &resolved, value);

                    if let Some(assignee) = *assignee {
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

fn operand<'ctx>(
    bindings: &HashMap<usize, Binding<'ctx>>,
    builder: &Builder<'ctx>,
    context: &'ctx Context,
    module: &Module<'ctx>,
    resolved: &Vec<Resolved>,
    this: &Value
) -> BasicValueEnum<'ctx> {
    match this {
        Value::Function { arguments, index } => {
            let Resolved::Function { symbol, .. } = &resolved[*index] else {
                unreachable!()
            };

            let arguments: Vec<BasicMetadataValueEnum<'ctx>> = arguments.iter().map(|argument| operand(bindings, builder, context, module, resolved, argument).into()).collect();

            builder.build_call(module.get_function(symbol).unwrap(), &arguments, "").unwrap().try_as_basic_value().basic().unwrap()
        },
        Value::Intrinsic(intrinsic) => match intrinsic {
            Intrinsic::Operation(operation) => match operation {
                Operation::Add(operands) => {
                    let (a, b) = operands.as_ref();
                    
                    todo!()
                }
            },
            Intrinsic::Primitive(primitive) => match primitive {
                Primitive::Absent => todo!(),
                Primitive::String(string) => todo!()
            },
            Intrinsic::Process(process) => match process {
                Process::Exit(code) => todo!()
            }
        },
        Value::Literal { r#type: numeric, value } => r#type(context, &Type::Numeric(*numeric)).into_int_type().const_int_from_string(value, StringRadix::Decimal).unwrap().as_basic_value_enum(),
        Value::Variable(index) => match bindings.get(index).unwrap() {
            Binding::Constant(value) => *value,
            Binding::Variable { pointer, r#type } => builder.build_load(*r#type, *pointer, "").unwrap()
        }
    }
}