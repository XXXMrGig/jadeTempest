use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("jadeTempest")
        .unwrap()
        .assert()
        .success();
}