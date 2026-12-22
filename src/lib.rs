pub mod design;
pub mod model;
pub mod paint;
pub mod providers;
pub mod recovery;
pub mod transfer;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use windows::{Win32::Storage::FileSystem::*, core::HSTRING};

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("Windows user profile required"))
        .join("IslandDesktop")
}
pub fn bundle() -> PathBuf {
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned()
}

pub fn atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    unsafe {
        MoveFileExW(
            &HSTRING::from(tmp.as_os_str()),
            &HSTRING::from(path.as_os_str()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(io::Error::other)
}
pub fn save<T: serde::Serialize>(name: &str, value: &T) -> io::Result<()> {
    atomic(&home().join(name), &serde_json::to_vec_pretty(value)?)
}
pub fn read<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(home().join(name)).ok()?).ok()
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
