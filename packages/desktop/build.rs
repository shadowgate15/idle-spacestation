fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    app_icon::add_to_mac_app("idle-spacestation");
}
