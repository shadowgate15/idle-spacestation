//! What the iPhone app's files repeat from elsewhere. Nothing but these tests would notice if one
//! changed without the other.

const INFO: &str = include_str!("../ios/Info.plist");

/// The text of the value that follows a key in Info.plist.
fn info(key: &str) -> &'static str {
    INFO.split_once(&format!("<key>{key}</key>"))
        .and_then(|(_, rest)| rest.split_once("<string>"))
        .and_then(|(_, rest)| rest.split_once("</string>"))
        .unwrap_or_else(|| panic!("Info.plist has no {key}"))
        .0
}

#[test]
fn players_see_the_version_in_cargo_toml() {
    assert_eq!(
        info("CFBundleShortVersionString"),
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn dx_installs_the_app_by_the_identifier_it_has() {
    let setting = format!("identifier = \"{}\"", info("CFBundleIdentifier"));
    assert!(include_str!("../Dioxus.toml").contains(&setting));
}

#[test]
fn the_code_is_built_for_the_oldest_ios_the_app_installs_on() {
    let setting = format!(
        "IPHONEOS_DEPLOYMENT_TARGET = \"{}\"",
        info("MinimumOSVersion")
    );
    assert!(include_str!("../../../.cargo/config.toml").contains(&setting));
}

#[test]
fn the_launch_screen_is_the_color_of_the_game_behind_it() {
    let theme = include_str!("../../ui/assets/styling/theme.css");
    let (light, dark) = theme
        .split_once("--surface: light-dark(#")
        .and_then(|(_, rest)| rest.split_once(");"))
        .and_then(|(colors, _)| colors.split_once(", #"))
        .expect("theme.css gives the background in light and dark");
    let [light, dark] = [light, dark].map(|color| {
        let color = color.to_uppercase();
        format!(
            r#""red": "0x{}", "green": "0x{}", "blue": "0x{}""#,
            &color[..2],
            &color[2..4],
            &color[4..]
        )
    });

    let launch = include_str!("../ios/Assets.xcassets/LaunchBackground.colorset/Contents.json");
    let (in_light, in_dark) = launch
        .split_once("\"appearances\"")
        .expect("the launch screen has a dark color");
    assert!(in_light.contains(&light), "light should be {light}");
    assert!(in_dark.contains(&dark), "dark should be {dark}");
}
