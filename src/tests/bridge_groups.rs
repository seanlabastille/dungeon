use crate::tests::support::{run_input, TestInput};

#[test]
fn xcode_group_adds_bridge_env_vars() {
    let input = TestInput {
        toml: "",
        args: &["run", "--xcode"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("--env DUNGEON_BRIDGE_HOST=host.containers.internal"),
        "expected DUNGEON_BRIDGE_HOST in: {}",
        output.command
    );
    assert!(
        output.command.contains("--env DUNGEON_BRIDGE_PORT=7331"),
        "expected DUNGEON_BRIDGE_PORT in: {}",
        output.command
    );
}

#[test]
fn xcode_group_mounts_bridge_client() {
    let input = TestInput {
        toml: "",
        args: &["run", "--xcode"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("dungeon/bridge/dungeon-bridge:/usr/local/bin/dungeon-bridge:ro"),
        "expected dungeon-bridge mount in: {}",
        output.command
    );
}

#[test]
fn xcode_group_mounts_xcode_build_wrapper() {
    let input = TestInput {
        toml: "",
        args: &["run", "--xcode"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("dungeon/bridge/xcode-build:/usr/local/bin/xcode-build:ro"),
        "expected xcode-build mount in: {}",
        output.command
    );
    // Should NOT have android-build
    assert!(
        !output.command.contains("android-build"),
        "should not have android-build in: {}",
        output.command
    );
}

#[test]
fn android_group_mounts_android_build_wrapper() {
    let input = TestInput {
        toml: "",
        args: &["run", "--android"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("dungeon/bridge/android-build:/usr/local/bin/android-build:ro"),
        "expected android-build mount in: {}",
        output.command
    );
    // Should NOT have xcode-build
    assert!(
        !output.command.contains("xcode-build"),
        "should not have xcode-build in: {}",
        output.command
    );
}

#[test]
fn android_group_adds_bridge_env_vars() {
    let input = TestInput {
        toml: "",
        args: &["run", "--android"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("--env DUNGEON_BRIDGE_HOST=host.containers.internal"),
        "expected DUNGEON_BRIDGE_HOST in: {}",
        output.command
    );
}

#[test]
fn combined_xcode_android_mounts_all_wrappers() {
    let input = TestInput {
        toml: "",
        args: &["run", "--xcode", "--android"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("dungeon/bridge/dungeon-bridge:/usr/local/bin/dungeon-bridge:ro"),
        "expected dungeon-bridge mount in: {}",
        output.command
    );
    assert!(
        output.command.contains("dungeon/bridge/xcode-build:/usr/local/bin/xcode-build:ro"),
        "expected xcode-build mount in: {}",
        output.command
    );
    assert!(
        output.command.contains("dungeon/bridge/android-build:/usr/local/bin/android-build:ro"),
        "expected android-build mount in: {}",
        output.command
    );
}

#[test]
fn combined_claude_xcode_merges_correctly() {
    let input = TestInput {
        toml: "",
        args: &["run", "--claude", "--xcode"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    // Should have claude mount
    assert!(
        output.command.contains(".claude:/home/dungeon/.claude:rw"),
        "expected claude mount in: {}",
        output.command
    );
    // Should have bridge env vars
    assert!(
        output.command.contains("--env DUNGEON_BRIDGE_HOST=host.containers.internal"),
        "expected DUNGEON_BRIDGE_HOST in: {}",
        output.command
    );
    // Should have dungeon-bridge and xcode-build mounts
    assert!(
        output.command.contains("dungeon-bridge:/usr/local/bin/dungeon-bridge:ro"),
        "expected dungeon-bridge mount in: {}",
        output.command
    );
}

#[test]
fn no_bridge_groups_no_bridge_mounts() {
    let input = TestInput {
        toml: "",
        args: &["run", "--claude"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        !output.command.contains("dungeon-bridge"),
        "should not have bridge mounts without bridge group in: {}",
        output.command
    );
}

#[test]
fn xcode_group_injects_host_cwd() {
    let input = TestInput {
        toml: "",
        args: &["run", "--xcode"],
        env: &[],
        cwd_name: "myapp",
        cwd_entries: &[],
    };
    let output = run_input(input);
    assert!(
        output.command.contains("--env DUNGEON_HOST_CWD="),
        "expected DUNGEON_HOST_CWD in: {}",
        output.command
    );
}
