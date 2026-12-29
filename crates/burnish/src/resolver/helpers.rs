use std::{collections::{HashMap, HashSet}, mem::take};

use crate::{parser::{self, Construct, Expression, Field}, resolver::{Operand, Operation, Resolved, Type}};

pub(super) fn bodies(
    functions: Vec<(Vec<Construct>, usize, HashMap<String, usize>)>,
    lookup: HashMap<String, usize>,
    resolved: &mut Vec<Resolved>
) {
    
    for (ob, index, mut locals) in functions {
        let mut operations = Vec::new();
        let mut variables = Vec::new();
        
        for construct in ob {
            match construct {
                Construct::Expression(this) => operations.push(Operation {
                    assignment: None,
                    value: expression(&locals, &lookup, this)
                }),
                Construct::Return(value) => operations.push(Operation {
                    assignment: Some(index),
                    value: expression(&locals, &lookup, value)
                }),
                Construct::Variable { field: Field { mutability, name, r#type }, value } => {
                    let index = resolved.len();
                    resolved.push(Resolved::Field {
                        mutability,
                        r#type: translate(Some(r#type))
                    });
                    
                    operations.push(Operation {
                        assignment: Some(index),
                        value: expression(&locals, &lookup, value)
                    });

                    locals.insert(name, index);
                    variables.push(index);
                },
                _ => unreachable!()
            }
        }
        
        match &mut resolved[index] {
            Resolved::Function { body, locals, .. } => {
                *body = operations;
                *locals = variables;
            },
            _ => unreachable!()
        }
    }
}

fn expression(
    locals: &HashMap<String, usize>,
    lookup: &HashMap<String, usize>,
    this: Expression
) -> Option<Operand> {
    match this {
        Expression::Binary { left, operation, right } => match operation {
            parser::Operation::Add => expression(locals, lookup, Expression::Call {
                arguments: vec![*left, *right],
                name: "core::operations::add".to_string()
            })
        },
        Expression::Call { arguments, name } => {
            let index = match lookup.get(&name) {
                Some(&index) => index,
                None => panic!("{} is not declared", name)
            };
            
            Some(Operand::Function {
                arguments: arguments.into_iter().map(|argument| expression(locals, lookup, argument)).collect(),
                index
            })
        },
        Expression::Literal(literal) => Some(Operand::Literal(literal)),
        Expression::Name(name) => match locals.get(&name) {
            Some(&index) => Some(Operand::Variable(index)),
            None => panic!("{} is not declared", name)
        }
    }
}

fn field(
    Field { mutability, name, r#type }: Field,
    locals: &mut HashMap<String, usize>,
    resolved: &mut Vec<Resolved>
) -> usize {
    let index = resolved.len();
    locals.insert(name, index);
    
    resolved.push(Resolved::Field {
        mutability,
        r#type: translate(Some(r#type))
    });

    index
}

pub(super) fn flatten(
    constructs: Vec<Construct>,
    functions: &mut Vec<Construct>,
    prefix: &str
) {
    let mut names = HashSet::new();

    for mut construct in constructs {
        match &mut construct {
            Construct::Function { name, .. } => {
                if !names.insert(name.clone()) {
                    panic!("{} is declared twice in {}", name, prefix);
                }
                *name = format!("{}::{}", prefix, name);

                functions.push(construct);
            },
            Construct::Module { body, name } => flatten(take(body), functions, &format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}

pub(super) fn signatures(functions: Vec<Construct>) -> (
    Vec<(Vec<Construct>, usize, HashMap<String, usize>)>,
    HashMap<String, usize>,
    Vec<Resolved>
) {
    let mut iterator = Vec::new();
    let mut lookup = HashMap::new();
    let mut resolved = Vec::new();
    
    for function in functions {
        match function {
            Construct::Function { body, export, name: symbol, parameters, r#return } => {
                let mut locals = HashMap::new();
                let parameters = parameters.into_iter().map(|parameter| field(parameter, &mut locals, &mut resolved)).collect();
                
                let index = resolved.len();
                iterator.push((body, index, locals));
                lookup.insert(symbol.clone(), index);
                
                resolved.push(Resolved::Function {
                    body: Vec::new(),
                    export,
                    locals: Vec::new(),
                    parameters,
                    r#return: translate(r#return),
                    symbol
                });
            },
            _ => unreachable!()
        }
    }

    (iterator, lookup, resolved)
}

pub(super) fn translate(r#type: Option<String>) -> Type {
    match r#type {
        Some(r#type) => if let Some(bits) = r#type.strip_prefix("signed") {
            if bits.is_empty() {
                // Platform pointer size, `signed`, hardcoded right now
                Type::Signed(64)
            }
            else {
                let bits: u32 = bits.parse().expect("signed must be suffixed with digits");
                if bits == 0 {
                    panic!("Cannot have an integer width of 0 bits");
                }
                else if bits > 8388608 {
                    panic!("LLVM only supports an integer bit width of up to 8388608");
                }
                
                Type::Signed(bits)
            }
        }
        else if r#type == "absent" {
            Type::Absent
        }
        else {
            panic!("{} is not a type", r#type);
        },
        None => Type::Absent
    }
}