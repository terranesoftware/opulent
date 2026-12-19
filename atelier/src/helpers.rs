use std::{env::set_current_dir, io::Result, path::{Path, PathBuf}};

use crate::{generate, lex, parse};

pub(super) fn build(path: Option<PathBuf>) -> Result<()> {
    if let Some(path) = path {
        set_current_dir(path)?;
    }
    
    let tokens = lex(Path::new("source/main.op").to_path_buf())?;
    let constructs = parse(tokens);
    generate(constructs);

    Ok(())
}