use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct BridgeRequest {
    pub cmd: String,
    pub args: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BridgeResult {
    pub exit_code: i32,
}

#[derive(Debug, Serialize)]
pub struct BridgeError {
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_request_with_all_fields() {
        let json = r#"{"cmd":"xcodebuild","args":["-project","Foo.xcodeproj"],"cwd":"/tmp/project"}"#;
        let req: BridgeRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.cmd, "xcodebuild");
        assert_eq!(req.args, vec!["-project", "Foo.xcodeproj"]);
        assert_eq!(req.cwd.as_deref(), Some("/tmp/project"));
    }

    #[test]
    fn parse_request_without_cwd() {
        let json = r#"{"cmd":"echo","args":["hello"]}"#;
        let req: BridgeRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.cmd, "echo");
        assert_eq!(req.args, vec!["hello"]);
        assert!(req.cwd.is_none());
    }

    #[test]
    fn serialize_result() {
        let result = BridgeResult { exit_code: 0 };
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, r#"{"exit_code":0}"#);
    }

    #[test]
    fn serialize_error() {
        let err = BridgeError {
            error: "command not allowed".to_string(),
        };
        let json = serde_json::to_string(&err).unwrap();
        assert!(json.contains("command not allowed"));
    }
}
