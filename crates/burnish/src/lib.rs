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

use toml::{Table, from_str};

pub fn burnish(
    path: Option<PathBuf>,
    target: &str
) -> Result<(), Error> {
    if let Some(path) = path {
        set_current_dir(path)?;
    }
    let current = current_dir()?;

    let file = read_to_string("chalice.toml")?;
    let chalice = from_str::<Table>(&file)?;

    let name = chalice.get("name").expect("Missing a name entry").as_str().unwrap();
    let r#type = chalice.get("type").expect("Missing a type entry").as_str().unwrap();
    let dependencies = chalice.get("dependencies").expect("Missing a dependencies table").as_table().unwrap();
    for (_, value) in dependencies {
        // Temporary
        let path = value.as_table().unwrap().get("path").unwrap().as_str().unwrap();
        burnish(Some(PathBuf::from(path)), target)?;
        set_current_dir(&current)?;
    }

    let tokens = match r#type {
        "binary" => lex(Path::new("source/main.op").to_path_buf())?,
        "library" => lex(Path::new("source/root.op").to_path_buf())?,
        _ => panic!("Not a valid chalice type")
    };
    let unresolved = parse(Path::new("source"), tokens)?;
    let resolved = resolve(unresolved, name);
    generate(name, resolved, target);

    Ok(())
}