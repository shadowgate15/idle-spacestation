mod drawing;

use std::{fs, path::Path};

#[test]
fn every_export_is_drawn_from_the_current_icon() {
    let packages = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let outdated: Vec<String> = drawing::exports()
        .expect("the icon can be drawn")
        .into_iter()
        .filter(|(path, bytes)| fs::read(packages.join(path)).ok().as_ref() != Some(bytes))
        .map(|(path, _)| path)
        .collect();
    assert!(
        outdated.is_empty(),
        "run `cargo run -p app-icon --example export` to update {outdated:?}"
    );
}
