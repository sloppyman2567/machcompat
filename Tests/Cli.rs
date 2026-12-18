use std::process::Command;

#[test]
fn prints_version() {
    let expected = format!("machcompat {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_machcompat"))
            .arg(flag)
            .output()
            .expect("run machcompat");
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    }
}
