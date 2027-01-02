use std::{collections::{HashMap, HashSet}, mem::take};

use crate::{parser::{self, Construct, Expression, Field}, resolver::{Assignment, Numeric, Resolved, Type, Value}};

pub(super) fn bodies(
    functions: Vec<(Vec<Construct>, usize, HashMap<String, usize>)>,
    lookup: HashMap<String, usize>,
    resolved: &mut Vec<Resolved>
) {
    
    for (ob, index, mut locals) in functions {
        let mut assignments = Vec::new();
        let mut variables = Vec::new();
        
        for construct in ob {
            match construct {
                Construct::Expression(this) => assignments.push(Assignment {
                    assignee: None,
                    value: expression(None, &locals, &lookup, resolved, this)
                }),
                Construct::Return(value) => {
                    let Resolved::Function { r#return, .. } = &resolved[index] else {
                        unreachable!()
                    };
                    
                    assignments.push(Assignment {
                        assignee: Some(index),
                        value: expression(Some(r#return), &locals, &lookup, resolved, value)
                    })
                },
                Construct::Variable { field: Field { mutability, name, r#type }, value } => {
                    let index = resolved.len();
                    let r#type = translate(Some(r#type));
                    
                    assignments.push(Assignment {
                        assignee: Some(index),
                        value: expression(Some(&r#type), &locals, &lookup, resolved, value)
                    });
                    resolved.push(Resolved::Field {
                        mutability,
                        r#type
                    });

                    locals.insert(name, index);
                    variables.push(index);
                },
                _ => unreachable!()
            }
        }
        
        match &mut resolved[index] {
            Resolved::Function { body, locals, .. } => {
                *body = assignments;
                *locals = variables;
            },
            _ => unreachable!()
        }
    }
}

fn expression(
    expected: Option<&Type>,
    locals: &HashMap<String, usize>,
    lookup: &HashMap<String, usize>,
    resolved: &Vec<Resolved>,
    this: Expression
) -> Value {
    match this {
        Expression::Binary { left, operation, right } => match operation {
            parser::Operation::Add => expression(expected, locals, lookup, resolved, Expression::Call {
                arguments: vec![*left, *right],
                name: "intrinsics::operations::add".to_string()
            })
        },
        Expression::Call { arguments, name } => {
            if let Some(path) = name.strip_prefix("intrinsics::") {
                return intrinsic(path);
            }
            
            let index = match lookup.get(&name) {
                Some(&index) => index,
                None => panic!("{} is not declared", name)
            };

            let Resolved::Function { parameters, .. } = &resolved[index] else {
                unreachable!();
            };

            let al = arguments.len();
            let pl = parameters.len();
            assert_eq!(al, pl, "Function takes has {} parameters but {} arguments were supplied", pl, al);
            
            Value::Function {
                arguments: arguments.into_iter().zip(parameters).map(|(argument, parameter)| {
                    let Resolved::Field { r#type, .. } = &resolved[*parameter] else {
                        unreachable!();
                    };
                    
                    expression(Some(r#type), locals, lookup, resolved, argument)
                }).collect(),
                index
            }
        },
        Expression::Literal(value) => Value::Literal {
            r#type: match expected {
                Some(r#type) => match r#type {
                    Type::Numeric(numeric) => *numeric,
                    _ => panic!("Expected a numeric type")
                },
                None => panic!("Ambiguous numeric literal")
            },
            value
        },
        Expression::Name(name) => match locals.get(&name) {
            Some(&index) => Value::Variable(index),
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
    prefix: String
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
            Construct::Module { body, name } => flatten(take(body), functions, format!("{}::{}", prefix, name)),
            _ => ()
        }
    }
}

fn intrinsic(path: &str) -> Value {
    todo!()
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
        Some(r#type) => match r#type.as_str() {
            "absent" => Type::Absent,
            _ => if let Some(bits) = r#type.strip_prefix("signed") {
                Type::Numeric(Numeric::Signed(validate(bits)))
            }
            else if let Some(bits) = r#type.strip_prefix("unsigned") {
                Type::Numeric(Numeric::Unsigned(validate(bits)))
            }
            else {
                panic!("{} is not a type", r#type);
            }
        },
        None => Type::Absent
    }
}

fn validate(bits: &str) -> u32 {
    if bits.is_empty() {
        usize::BITS
    }
    else {
        let bits: u32 = bits.parse().expect("signed/unsigned must be suffixed with digits");
        if bits == 0 {
            panic!("Cannot have an integer width of 0 bits");
        }
        else if bits > 8388608 {
            panic!("LLVM only supports an integer bit width of up to 8388608");
        }

        bits
    }
}