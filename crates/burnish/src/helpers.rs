use std::{env::set_current_dir, fs::read_to_string, path::{Path, PathBuf}};

use toml::{Table, from_str};

use crate::{Error, generate, lex, parse};

pub(super) fn build(
    path: Option<PathBuf>,
    target: &str
) -> Result<(), Error> {
    if let Some(path) = path {
        set_current_dir(path)?;
    }

    let file = read_to_string("chalice.toml")?;
    let chalice = from_str::<Table>(&file)?;

    let name = chalice.get("name").expect("Missing a name entry").as_str().unwrap();
    let dependencies = chalice.get("dependencies").expect("Missing a dependencies table").as_table().unwrap();
    for (_, value) in dependencies {
        // Temporary
        let path = value.as_table().unwrap().get("path").unwrap().as_str().unwrap();
        build(Some(PathBuf::from(path)), target)?;
    }
    
    let tokens = lex(Path::new("source/main.op").to_path_buf())?;
    let constructs = parse(Path::new("source"), tokens)?;
    generate(constructs, name, target);

    Ok(())
}