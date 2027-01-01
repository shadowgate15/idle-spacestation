//! Puts the app icon, and what else a phone app needs, where `dx` has no setting for them.
//!
//! `dx` 0.7 gives phone apps and a served Mac app its own icon. It has already laid out the app's
//! project when Cargo runs, so the build scripts of `mobile` and `desktop` add ours to it, much as
//! `wry` adds its Kotlin files. Without `dx` there is no project, and these do nothing.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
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
    add(&exports("android"), main);
}

/// Adds the compiled `Assets.xcassets` and the privacy manifest from a folder to the iPhone and iPad
/// app that `dx` is building from the binary.
pub fn add_to_ios_app(binary: &str, folder: &Path) {
    let apps = apple_apps(binary, "ios");
    if apps.is_empty() {
        return;
    }
    let assets = compile_assets(&folder.join("Assets.xcassets"))
        .unwrap_or_else(|error| panic!("the iPhone app's assets can't be compiled: {error}"));
    let privacy = Path::new("PrivacyInfo.xcprivacy");
    for app in apps {
        add(&assets, &app);
        add(&folder.join(privacy), &app.join(privacy));
    }
}

/// Compiles an asset catalog into files that iOS reads, and returns their folder.
fn compile_assets(catalog: &Path) -> io::Result<PathBuf> {
    println!("cargo:rerun-if-changed={}", catalog.display());
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets it for build scripts"));
    let compiled = out.join("assets");
    let archive = compiled.join("Assets.car");
    // Two runs of `actool` may not write the same bytes, and a change makes Cargo run this again.
    if fs::metadata(&archive)
        .and_then(|archive| archive.modified())
        .is_ok_and(|compiled| newest(catalog).is_ok_and(|changed| changed < compiled))
    {
        return Ok(compiled);
    }

    let target = env::var("TARGET").expect("Cargo sets it for build scripts");
    let platform = if target == "aarch64-apple-ios" {
        "iphoneos"
    } else {
        "iphonesimulator"
    };
    let oldest_ios = env::var("IPHONEOS_DEPLOYMENT_TARGET").expect("set in .cargo/config.toml");
    fs::create_dir_all(&compiled)?;
    let output = Command::new("xcrun")
        .args(["actool", "--output-format", "human-readable-text"])
        .args(["--errors", "--warnings", "--app-icon", "AppIcon"])
        .args(["--target-device", "iphone", "--target-device", "ipad"])
        .args(["--platform", platform])
        .args(["--minimum-deployment-target", &oldest_ios])
        // What it says belongs in Info.plist is there already.
        .arg("--output-partial-info-plist")
        .arg(out.join("assets-info.plist"))
        .arg("--compile")
        .arg(&compiled)
        .arg(catalog)
        .output()?;
    // It can fail and still report success.
    if !output.status.success() || !archive.is_file() {
        return Err(io::Error::other(format!(
            "actool: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(compiled)
}

/// When anything in a folder last changed.
fn newest(path: &Path) -> io::Result<SystemTime> {
    let mut newest = fs::metadata(path)?.modified()?;
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            newest = newest.max(self::newest(&entry?.path())?);
        }
    }
    Ok(newest)
}

/// Adds the icon to the Mac app that `dx` is building from the binary.
pub fn add_to_mac_app(binary: &str) {
    for app in apple_apps(binary, "macos") {
        add(&exports("macos"), &app.join("Contents/Resources"));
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

fn exports(platform: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("exports")
        .join(platform)
}

/// Copies a file, or what is in a folder. `dx` empties or rewrites some of these at each start, so
/// Cargo is told to run the build script again when they change.
fn add(from: &Path, to: &Path) {
    copy(from, to).unwrap_or_else(|error| panic!("{from:?} can't be copied to {to:?}: {error}"));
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
        // Cargo would take a file this script has made for one that changed since it ran.
        if !from.starts_with(env::var_os("OUT_DIR").expect("Cargo sets it for build scripts")) {
            println!("cargo:rerun-if-changed={}", from.display());
        }
        println!("cargo:rerun-if-changed={}", to.display());
    }
    Ok(())
}
