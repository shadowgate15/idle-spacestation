use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    app_icon::add_to_android_app();
    app_icon::add_to_ios_app("mobile", &Path::new(env!("CARGO_MANIFEST_DIR")).join("ios"));
}
