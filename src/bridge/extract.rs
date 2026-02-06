use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use crate::error::AppError;

const CLIENT_SCRIPT: &str = include_str!("client.py");
const XCODE_BUILD_SCRIPT: &str = include_str!("xcode_build.py");
const ANDROID_BUILD_SCRIPT: &str = include_str!("android_build.py");

fn bridge_dir() -> Result<PathBuf, AppError> {
    if cfg!(target_os = "macos") {
        // On macOS, podman machine shares the home directory via virtiofs
        // but not /tmp, so scripts must live under $HOME.
        let home = dirs::home_dir()
            .ok_or_else(|| AppError::message("unable to resolve home directory"))?;
        Ok(home.join(".local").join("share").join("dungeon").join("bridge"))
    } else {
        // On Linux, podman runs natively and /tmp is directly accessible.
        Ok(PathBuf::from("/tmp/dungeon-bridge"))
    }
}

pub fn extract_bridge_scripts() -> Result<PathBuf, AppError> {
    let dir = bridge_dir()?;
    fs::create_dir_all(&dir).map_err(|e| {
        AppError::message(format!("failed to create {}: {}", dir.display(), e))
    })?;

    write_executable(&dir.join("dungeon-bridge"), CLIENT_SCRIPT)?;
    write_executable(&dir.join("xcode-build"), XCODE_BUILD_SCRIPT)?;
    write_executable(&dir.join("android-build"), ANDROID_BUILD_SCRIPT)?;

    Ok(dir)
}

fn write_executable(path: &Path, content: &str) -> Result<(), AppError> {
    fs::write(path, content)
        .map_err(|e| AppError::message(format!("failed to write {}: {}", path.display(), e)))?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|e| AppError::message(format!("failed to chmod {}: {}", path.display(), e)))?;
    Ok(())
}
