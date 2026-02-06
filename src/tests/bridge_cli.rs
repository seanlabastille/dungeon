use crate::cli::{self, ParsedCommand};

#[test]
fn parse_bridge_default_port() {
    let args = vec!["bridge".to_string()];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Bridge(cfg) => {
            assert_eq!(cfg.addr, "127.0.0.1:7331");
            assert!(cfg.extra_allow.is_empty());
        }
        _ => panic!("expected Bridge command"),
    }
}

#[test]
fn parse_bridge_custom_port() {
    let args = vec![
        "bridge".to_string(),
        "--port".to_string(),
        "9999".to_string(),
    ];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Bridge(cfg) => {
            assert_eq!(cfg.addr, "127.0.0.1:9999");
        }
        _ => panic!("expected Bridge command"),
    }
}

#[test]
fn parse_bridge_with_allow() {
    let args = vec![
        "bridge".to_string(),
        "--allow".to_string(),
        "cargo".to_string(),
        "--allow".to_string(),
        "npm".to_string(),
    ];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Bridge(cfg) => {
            assert_eq!(cfg.extra_allow, vec!["cargo", "npm"]);
        }
        _ => panic!("expected Bridge command"),
    }
}

#[test]
fn parse_bridge_with_port_and_allow() {
    let args = vec![
        "bridge".to_string(),
        "--port".to_string(),
        "8080".to_string(),
        "--allow".to_string(),
        "make".to_string(),
    ];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Bridge(cfg) => {
            assert_eq!(cfg.addr, "127.0.0.1:8080");
            assert_eq!(cfg.extra_allow, vec!["make"]);
        }
        _ => panic!("expected Bridge command"),
    }
}

#[test]
fn parse_non_bridge_falls_through_to_run() {
    let args = vec!["--version".to_string()];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Run(parsed) => {
            assert!(parsed.show_version);
        }
        _ => panic!("expected Run command"),
    }
}

#[test]
fn parse_run_subcommand_falls_through_to_run() {
    let args = vec!["run".to_string()];
    let result = cli::parse_command(args).unwrap();
    match result {
        ParsedCommand::Run(_) => {}
        _ => panic!("expected Run command"),
    }
}
