use std::path::PathBuf;

/// The folder the system gives this app for its own files.
#[cfg(target_os = "android")]
pub fn app_data() -> Option<PathBuf> {
    manganis::android::with_activity(|env, activity| {
        let folder = env
            .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])
            .and_then(|folder| folder.l())
            .ok()?;
        let path = env
            .call_method(folder, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .and_then(|path| path.l())
            .ok()?;
        let path = String::from(env.get_string(&path.into()).ok()?);
        Some(path.into())
    })
}

/// The folder the system gives this app for its own files.
#[cfg(not(target_os = "android"))]
pub fn app_data() -> Option<PathBuf> {
    dirs::data_dir()
}
