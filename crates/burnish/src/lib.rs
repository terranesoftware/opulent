mod error;
use std::{env::{current_dir, set_current_dir}, fs::read_to_string, path::{Path, PathBuf}};

pub use error::Error;

mod generator;
use generator::generate;

mod lexer;
use lexer::lex;

mod parser;
use parser::parse;

mod resolver;
use resolver::resolve;

use toml::{Table, Value, from_str};

use crate::parser::Construct;

pub fn burnish(
    path: Option<PathBuf>,
    target: &str
) -> Result<(), Error> {
    let mut chalices = Vec::new();
    dependencies(&mut chalices, path.map_or_else(current_dir, Ok)?)?;
    
    let (_, name) = chalices.last().unwrap();
    let name = name.clone();
    let resolved = resolve(chalices);
    generate(name, resolved, target);

    Ok(())
}

fn dependencies(
    chalices: &mut Vec<(Vec<Construct>, String)>,
    current: PathBuf
) -> Result<(), Error> {
    set_current_dir(&current)?;
    
    let file = read_to_string("chalice.toml")?;
    let mut chalice = from_str::<Table>(&file)?;
    
    let Value::Table(dt) = chalice.remove("dependencies").expect("Missing a dependencies table") else {
        panic!("Expected dependencies to be a table");
    };
    for (_, value) in dt {
        // Temporary
        let path = value.as_table().unwrap().get("path").unwrap().as_str().unwrap();
        dependencies(chalices, PathBuf::from(path))?;
        set_current_dir(&current)?;
    }

    let Value::String(name) = chalice.remove("name").expect("Missing a name entry") else {
        panic!("Expected name to be a String");
    };
    let Value::String(r#type) = chalice.remove("type").expect("Missing a type entry") else {
        panic!("Expected type to be a String");
    };
    let tokens = match r#type.as_str() {
        "binary" => lex(Path::new("source/main.op").to_path_buf())?,
        "library" => lex(Path::new("source/root.op").to_path_buf())?,
        _ => panic!("Not a valid chalice type")
    };
    let constructs = parse(Path::new("source"), tokens)?;

    chalices.push((constructs, name));

    Ok(())
}