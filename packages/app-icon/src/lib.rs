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
    let Some(app) = apple_app(binary, "ios") else {
        return;
    };
    let assets = compile_assets(&folder.join("Assets.xcassets"))
        .unwrap_or_else(|error| panic!("the iPhone app's assets can't be compiled: {error}"));
    let privacy = Path::new("PrivacyInfo.xcprivacy");
    add(&assets, &app);
    add(&folder.join(privacy), &app.join(privacy));
}

/// Compiles an asset catalog into files that iOS reads, and returns their folder.
fn compile_assets(catalog: &Path) -> io::Result<PathBuf> {
    const OLDEST_IOS: &str = "IPHONEOS_DEPLOYMENT_TARGET";

    println!("cargo:rerun-if-changed={}", catalog.display());
    println!("cargo:rerun-if-env-changed={OLDEST_IOS}");
    let oldest_ios = env::var(OLDEST_IOS).expect("set in .cargo/config.toml");
    let compiled = out_dir().join("assets");
    let source = out_dir().join("assets-source.txt");

    // Two runs of `actool` may not write the same bytes, and a change makes Cargo run this again, so
    // compile only what hasn't been.
    let current = format!("{oldest_ios} {:?}", last_changed(catalog)?);
    if fs::read_to_string(&source).is_ok_and(|source| source == current) {
        return Ok(compiled);
    }
    for old in [&source, &compiled] {
        if old.is_dir() {
            fs::remove_dir_all(old)?;
        } else if old.exists() {
            fs::remove_file(old)?;
        }
    }
    fs::create_dir_all(&compiled)?;

    let target = env::var("TARGET").expect("Cargo sets it for build scripts");
    let platform = if target == "aarch64-apple-ios" {
        "iphoneos"
    } else {
        "iphonesimulator"
    };
    let output = Command::new("xcrun")
        .args(["actool", "--output-format", "human-readable-text"])
        .args(["--errors", "--warnings", "--app-icon", "AppIcon"])
        .args(["--target-device", "iphone", "--target-device", "ipad"])
        .args(["--platform", platform])
        .args(["--minimum-deployment-target", &oldest_ios])
        // What it says belongs in Info.plist is there already.
        .arg("--output-partial-info-plist")
        .arg(out_dir().join("assets-info.plist"))
        .arg("--compile")
        .arg(&compiled)
        .arg(catalog)
        .output()?;
    // It can fail and still report success.
    if !output.status.success() || !compiled.join("Assets.car").is_file() {
        return Err(io::Error::other(format!(
            "actool: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    fs::write(source, current)?;
    Ok(compiled)
}

/// When a file, or anything in a folder, last changed.
fn last_changed(path: &Path) -> io::Result<SystemTime> {
    let mut latest = fs::metadata(path)?.modified()?;
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            latest = latest.max(last_changed(&entry?.path())?);
        }
    }
    Ok(latest)
}

/// Adds the icon to the Mac app that `dx` is building from the binary.
pub fn add_to_mac_app(binary: &str) {
    if let Some(app) = apple_app(binary, "macos") {
        add(&exports("macos"), &app.join("Contents/Resources"));
    }
}

/// The `.app` folder `dx` has laid out for the binary. There may be one of the other profile too, which
/// is finished and may be signed, so it is left alone.
fn apple_app(binary: &str, system: &str) -> Option<PathBuf> {
    const APP_NAME: &str = "DIOXUS_PRODUCT_NAME";

    println!("cargo:rerun-if-env-changed={APP_NAME}");
    let name = env::var(APP_NAME).ok()?;
    let profile = env::var("PROFILE").expect("Cargo sets it for build scripts");
    let app = out_dir()
        .ancestors()
        .map(|target| {
            target
                .join("dx")
                .join(binary)
                .join(&profile)
                .join(system)
                .join(format!("{name}.app"))
        })
        .find(|app| app.is_dir());
    if app.is_none() {
        println!(
            "cargo:warning=no {name}.app to put the icon and other files in, so it lacks them"
        );
    }
    app
}

fn out_dir() -> PathBuf {
    PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets it for build scripts"))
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
        if !from.starts_with(out_dir()) {
            println!("cargo:rerun-if-changed={}", from.display());
        }
        println!("cargo:rerun-if-changed={}", to.display());
    }
    Ok(())
}
