const DEFAULT_ALLOWED: &[&str] = &[
    "xcodebuild",
    "xcrun",
    "simctl",
    "swift",
    "pod",
    "xcode-select",
    "codesign",
    "lipo",
    "actool",
    "ibtool",
    "gradle",
    "gradlew",
    "./gradlew",
    "adb",
    "sdkmanager",
    "avdmanager",
    "emulator",
    "echo",
];

pub struct Allowlist {
    allowed: Vec<String>,
}

impl Allowlist {
    pub fn new(extra: &[String]) -> Self {
        let mut allowed: Vec<String> = DEFAULT_ALLOWED.iter().map(|s| s.to_string()).collect();
        allowed.extend(extra.iter().cloned());
        Self { allowed }
    }

    pub fn is_allowed(&self, cmd: &str) -> bool {
        self.allowed.iter().any(|a| a == cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_allows_xcodebuild() {
        let list = Allowlist::new(&[]);
        assert!(list.is_allowed("xcodebuild"));
    }

    #[test]
    fn default_allows_gradle() {
        let list = Allowlist::new(&[]);
        assert!(list.is_allowed("gradle"));
    }

    #[test]
    fn default_allows_gradlew_with_path() {
        let list = Allowlist::new(&[]);
        assert!(list.is_allowed("./gradlew"));
    }

    #[test]
    fn default_rejects_rm() {
        let list = Allowlist::new(&[]);
        assert!(!list.is_allowed("rm"));
    }

    #[test]
    fn default_rejects_bash() {
        let list = Allowlist::new(&[]);
        assert!(!list.is_allowed("bash"));
    }

    #[test]
    fn extra_allows_custom_command() {
        let list = Allowlist::new(&["cargo".to_string()]);
        assert!(list.is_allowed("cargo"));
        assert!(list.is_allowed("xcodebuild"));
    }

    #[test]
    fn allows_echo_for_testing() {
        let list = Allowlist::new(&[]);
        assert!(list.is_allowed("echo"));
    }
}
