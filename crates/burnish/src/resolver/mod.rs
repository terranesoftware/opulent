mod helpers;
use helpers::flatten;

use std::collections::HashMap;

use crate::parser::Construct;

pub(super) fn resolve(
    constructs: Vec<Construct>,
    name: &str
) -> Vec<Construct> {
    let mut functions = Vec::new();
    let mut imports = HashMap::new();
    flatten(constructs, &mut functions, &mut imports, name);

    functions
}
