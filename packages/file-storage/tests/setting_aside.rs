use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use file_storage::FileStorage;
use session::{Storage, StorageKey};

/// The files in the game's folder whose names start like this.
fn files(app_data: &Path, start: &str) -> Vec<PathBuf> {
    let folder = fs::read_dir(app_data.join("idle-spacestation")).unwrap();
    folder
        .map(|file| file.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            name.starts_with(start)
        })
        .collect()
}

#[test]
fn a_station_set_aside_is_kept_to_the_byte_whatever_is_saved_after_it() {
    let app_data = tempfile::tempdir().unwrap();
    let storage = FileStorage::new(Some(app_data.path().to_path_buf()));
    storage.save(StorageKey::Station, "").unwrap();
    let station = files(app_data.path(), "station.json").remove(0);
    let first = b"{\"version\":\xff\x00";

    fs::write(&station, first).unwrap();
    storage.set_station_aside(Duration::from_secs(1)).unwrap();
    storage.save(StorageKey::Station, "second").unwrap();
    storage.set_station_aside(Duration::from_secs(2)).unwrap();
    storage.save(StorageKey::Station, "third").unwrap();

    let mut kept: Vec<_> = files(app_data.path(), "station-damaged-")
        .iter()
        .map(|path| fs::read(path).unwrap())
        .collect();
    kept.sort();
    assert_eq!(kept, [b"second".to_vec(), first.to_vec()]);
    assert_eq!(fs::read(&station).unwrap(), b"third");
}
