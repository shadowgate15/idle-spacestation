use dioxus::prelude::*;
use game::Service;

use crate::appearance::use_appearance_provider;
use crate::automation::{use_automation_dialog_provider, Automation};
#[cfg(debug_assertions)]
use crate::fast_forward::FastForward;
use crate::game_state::use_game_provider;
use crate::headline::Headline;
use crate::service_block::ServiceBlock;
use crate::shape::Shape;
use crate::strip::Strip;

const THEME_CSS: Asset = asset!("/assets/styling/theme.css");
const SCREEN_CSS: Asset = asset!("/assets/styling/screen.css");

/// The whole folder is an asset so that the font licenses ship with the fonts.
const FONTS: Asset = asset!("/assets/fonts");

/// The game's only screen. It places the regions; each region owns its contents and styles.
#[component]
pub fn GameScreen() -> Element {
    use_game_provider();
    let appearance = use_appearance_provider();
    let automation_dialog = use_automation_dialog_provider();

    #[cfg(debug_assertions)]
    let development_tools = rsx! {
        FastForward {}
    };
    #[cfg(not(debug_assertions))]
    let development_tools = rsx! {};

    rsx! {
        Fonts {}
        document::Stylesheet { href: THEME_CSS }
        document::Stylesheet { href: SCREEN_CSS }

        main {
            class: "screen",
            "data-appearance": appearance().name(),
            // Left out rather than false, because the attribute counts whatever its value is.
            inert: automation_dialog.is_open().then_some(true),
            Headline {}
            ServiceBlock { service: Service::Cooling }
            ServiceBlock { service: Service::Fabrication }
            Shape {}
            ServiceBlock { service: Service::LifeSupport }
            {development_tools}
            Strip {}
        }
        Automation {}
    }
}

/// Font faces are declared here rather than in a stylesheet because only `asset!` knows the
/// bundled folder's hashed name.
#[component]
fn Fonts() -> Element {
    let css = format!(
        r#"@font-face {{
    font-family: "Anybody";
    src: url("{FONTS}/Anybody.woff2") format("woff2");
    font-weight: 100 900;
    font-stretch: 50% 150%;
    font-display: swap;
}}
@font-face {{
    font-family: "Instrument Sans";
    src: url("{FONTS}/InstrumentSans.woff2") format("woff2");
    font-weight: 400 700;
    font-stretch: 75% 100%;
    font-display: swap;
}}"#
    );

    rsx! {
        document::Style { {css} }
    }
}
