mod helpers;
use helpers::flatten;

use crate::parser::Construct;

pub(super) fn resolve(
    constructs: Vec<Construct>,
    chalice: &str
) -> Vec<Construct> {
    // When `bump` is added, need a pre-pass to recursively reconstruct the "true" import path
    let mut functions = Vec::new();
    flatten(chalice, constructs, &mut functions, chalice);

    functions
}
