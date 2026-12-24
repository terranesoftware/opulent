mod helpers;
use helpers::flatten;

use crate::parser::Construct;

pub(super) fn resolve(
    constructs: Vec<Construct>,
    name: &str
) -> Vec<Construct> {
    let mut functions = Vec::new();
    flatten(constructs, &mut functions, name);

    functions
}