use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("mosaic_gentle")
        .unwrap()
        .assert()
        .success();
}