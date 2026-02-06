use std::path::Path;

use crate::config::Settings;

const BRIDGE_ENV_KEY: &str = "DUNGEON_BRIDGE_HOST";

/// Check if the resolved settings indicate a bridge group is active
/// by looking for DUNGEON_BRIDGE_HOST in the env vars.
pub fn needs_bridge(settings: &Settings) -> bool {
    if let Some(ref envs) = settings.env_vars {
        envs.iter().any(|e| e.starts_with(&format!("{}=", BRIDGE_ENV_KEY)))
    } else {
        false
    }
}

/// Inject bridge client mounts and host CWD env var into the settings.
/// `scripts_dir` is the path where bridge scripts were extracted.
/// `active_groups` lists the group names that are active.
pub fn inject_bridge_mounts(
    settings: &mut Settings,
    scripts_dir: &Path,
    active_groups: &[String],
) {
    let mounts = settings.mounts.get_or_insert_with(Vec::new);
    let envs = settings.env_vars.get_or_insert_with(Vec::new);

    // Always inject the main dungeon-bridge client
    let bridge_mount = format!(
        "{}:/usr/local/bin/dungeon-bridge:ro",
        scripts_dir.join("dungeon-bridge").display()
    );
    if !mounts.contains(&bridge_mount) {
        mounts.push(bridge_mount);
    }

    // Inject host CWD so bridge scripts can translate paths
    if let Ok(cwd) = std::env::current_dir() {
        let host_cwd_env = format!("DUNGEON_HOST_CWD={}", cwd.display());
        if !envs.iter().any(|e| e.starts_with("DUNGEON_HOST_CWD=")) {
            envs.push(host_cwd_env);
        }
    }

    // Inject per-group wrapper scripts
    let has_xcode = active_groups.iter().any(|g| g == "xcode");
    let has_android = active_groups.iter().any(|g| g == "android");

    if has_xcode {
        let mount = format!(
            "{}:/usr/local/bin/xcode-build:ro",
            scripts_dir.join("xcode-build").display()
        );
        if !mounts.contains(&mount) {
            mounts.push(mount);
        }
    }

    if has_android {
        let mount = format!(
            "{}:/usr/local/bin/android-build:ro",
            scripts_dir.join("android-build").display()
        );
        if !mounts.contains(&mount) {
            mounts.push(mount);
        }
    }
}
