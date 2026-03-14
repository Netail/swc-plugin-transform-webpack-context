use std::path::PathBuf;
use swc_core::{
    common::Mark,
    ecma::{
        parser::{EsSyntax, Syntax},
        transforms::{
            base::resolver,
            testing::{test, test_fixture},
        },
        visit::fold_pass,
    },
};
use swc_plugin_transform_webpack_context::TransformVisitor;

#[testing::fixture("tests/fixture/**/input.js")]
fn test(input: PathBuf) {
    let dir = input.parent().unwrap().to_path_buf();
    let output = dir.join("output.js");

    test_fixture(
        Syntax::Es(EsSyntax {
            ..Default::default()
        }),
        &|_| {
            let unresolved_mark = Mark::new();
            let top_level_mark = Mark::new();

            (
                resolver(unresolved_mark, top_level_mark, false),
                fold_pass(TransformVisitor {
                    unresolved_mark: Some(unresolved_mark),
                }),
            )
        },
        &input,
        &output,
        Default::default(),
    );
}
