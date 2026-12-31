//! Draws `icon.svg` in every size and shape the platforms need. Run it after changing the icon:
//! `cargo run -p app-icon --example export`

#[path = "../tests/drawing/mod.rs"]
mod drawing;

use std::{error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let packages = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for (path, bytes) in drawing::exports()? {
        let path = packages.join(path);
        fs::create_dir_all(path.parent().expect("every export is in a folder"))?;
        fs::write(path, bytes)?;
    }
    Ok(())
}
