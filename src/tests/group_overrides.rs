use crate::tests::support::{TestInput, assert_command};

#[test]
fn applies_group_and_cli_overrides() {
    let input = TestInput {
        toml: r#"
[general]
always_on_groups = ["codex"]
image = "localhost/dungeon-base"

[codex]
image = "localhost/dungeon-codex"
[obsidian]
image = "localhost/dungeon-obsidian"
"#,
        args: &["run", "--obsidian"],
        env: &[],
        cwd_name: "group-project",
        cwd_entries: &[],
    };

    let expected = "podman run -it --userns=keep-id:uid=1000,gid=1000 -w /home/dungeon/group-project --rm -v <CWD>:/home/dungeon/group-project localhost/dungeon-obsidian bash";

    assert_command(input, expected);
}
