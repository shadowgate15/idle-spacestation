//! Keeping the app sideways, which is the only way the game fits on a phone. A tablet or a resized
//! window may ignore this, and then the game itself asks for more width.

use dioxus::mobile::Config;

/// The app's window. iOS takes the orientations it may have from here.
pub fn sideways_window() -> Config {
    #[cfg(target_os = "ios")]
    {
        use dioxus::mobile::tao::platform::ios::{ValidOrientations, WindowBuilderExtIOS};
        use dioxus::mobile::WindowBuilder;

        Config::new()
            .with_window(WindowBuilder::new().with_valid_orientations(ValidOrientations::Landscape))
    }
    #[cfg(not(target_os = "ios"))]
    Config::new()
}

/// Tells Android that the app is only used sideways, either way up. Call it once the app runs,
/// because only then is there an activity to tell. It does nothing elsewhere.
pub fn stay_sideways() {
    #[cfg(target_os = "android")]
    {
        /// `ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE`.
        const SENSOR_LANDSCAPE: i32 = 6;

        manganis::android::with_activity(|env, activity| {
            env.call_method(
                activity,
                "setRequestedOrientation",
                "(I)V",
                &[SENSOR_LANDSCAPE.into()],
            )
            .ok()?;
            Some(())
        });
    }
}
