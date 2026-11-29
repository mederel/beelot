//! The MariaDB container of the database tests leaves nothing on the disk (#533): it keeps its data in a tmpfs instead of
//! an anonymous volume, and it carries the label by which it is removed once the test binary has exited.
//!
//! With `BEELOT_TEST_MARIADB_PORT` set (CI), the tests start no container and there is nothing to check.

#[path = "common/db.rs"]
mod db;

use std::process::Command;

fn inspect(id: &str, format: &str) -> String {
    let output = Command::new("docker")
        .args(["inspect", "--format", format, id])
        .output()
        .expect("docker");
    assert!(output.status.success(), "docker inspect {id}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[tokio::test]
async fn the_test_container_makes_no_volume_and_is_labelled_with_its_owner() {
    db::test_pool().await;
    let (id, _) = db::server();
    if id.is_empty() {
        return;
    }
    assert_eq!(
        inspect(id, "{{range .Mounts}}{{.Type}}:{{.Destination}} {{end}}"),
        "tmpfs:/var/lib/mysql",
        "the data is in a tmpfs, not in a volume"
    );
    assert_eq!(
        inspect(
            id,
            &format!("{{{{index .Config.Labels \"{}\"}}}}", db::OWNER_LABEL)
        ),
        std::process::id().to_string()
    );
}
