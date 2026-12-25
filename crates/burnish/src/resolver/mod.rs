mod helpers;
use helpers::flatten;

use crate::parser::Construct;

pub(super) fn resolve(
    constructs: Vec<Construct>,
    chalice: &str
) -> Vec<Construct> {
    let mut functions = Vec::new();
    flatten(constructs, &mut functions, chalice);

    functions
}
