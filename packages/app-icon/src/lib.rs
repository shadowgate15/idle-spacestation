//! Puts the app icon, and phones' name for the app, where `dx` has no setting for them.
//!
//! `dx` 0.7 gives phone apps and a served Mac app its own icon. It has already laid out the app's
//! project when Cargo runs, so the build scripts of `mobile` and `desktop` add ours to it, much as
//! `wry` adds its Kotlin files. Without `dx` there is no project, and these do nothing.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

/// Adds the icon and name to the Android project that `dx` is building.
pub fn add_to_android_app() {
    const KOTLIN_FOLDER: &str = "WRY_ANDROID_KOTLIN_FILES_OUT_DIR";

    println!("cargo:rerun-if-env-changed={KOTLIN_FOLDER}");
    let Some(kotlin) = env::var_os(KOTLIN_FOLDER).map(PathBuf::from) else {
        return;
    };
    // The folder is `src/main/kotlin/dev/dioxus/main`.
    let main = kotlin
        .ancestors()
        .find(|folder| folder.ends_with("src/main"))
        .expect("Kotlin files belong in src/main");
    add("android", main);
}

/// Adds the icon and name to the iPhone and iPad app that `dx` is building from the binary.
pub fn add_to_ios_app(binary: &str) {
    for app in apple_apps(binary, "ios") {
        add("ios", &app);
    }
}

/// Adds the icon to the Mac app that `dx` is building from the binary.
pub fn add_to_mac_app(binary: &str) {
    for app in apple_apps(binary, "macos") {
        add("macos", &app.join("Contents/Resources"));
    }
}

/// The `.app` folders `dx` has laid out for the binary: a debug one, a release one or both.
fn apple_apps(binary: &str, system: &str) -> Vec<PathBuf> {
    const APP_NAME: &str = "DIOXUS_PRODUCT_NAME";

    println!("cargo:rerun-if-env-changed={APP_NAME}");
    let Ok(name) = env::var(APP_NAME) else {
        return Vec::new();
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets it for build scripts"));
    let apps: Vec<PathBuf> = out
        .ancestors()
        .flat_map(|target| {
            ["debug", "release"].map(|profile| {
                target
                    .join("dx")
                    .join(binary)
                    .join(profile)
                    .join(system)
                    .join(format!("{name}.app"))
            })
        })
        .filter(|app| app.is_dir())
        .collect();
    if apps.is_empty() {
        println!("cargo:warning=no {name}.app to put the icon in, so it keeps the Dioxus icon");
    }
    apps
}

/// Copies the exports for a platform into a folder. `dx` empties or rewrites some of these at each
/// start, so Cargo is told to run the build script again when they change.
fn add(platform: &str, to: &Path) {
    let from = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("exports")
        .join(platform);
    copy(&from, to).unwrap_or_else(|error| panic!("the icon can't be copied to {to:?}: {error}"));
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else {
        // Writing a file makes Cargo run the script again next time, so write only what differs.
        let ours = fs::read(from)?;
        if fs::read(to).ok().as_ref() != Some(&ours) {
            fs::write(to, ours)?;
        }
        println!("cargo:rerun-if-changed={}", from.display());
        println!("cargo:rerun-if-changed={}", to.display());
    }
    Ok(())
}
