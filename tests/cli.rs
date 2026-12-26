use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn reports_duplicate_group_and_reclaimable_bytes() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("one.txt"), "same content").unwrap();
    std::fs::write(dir.path().join("two.txt"), "same content").unwrap();

    Command::cargo_bin("cli-duplicate-finder")
        .unwrap()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Group 1")
                .and(predicate::str::contains("12 bytes reclaimable")),
        );
}
