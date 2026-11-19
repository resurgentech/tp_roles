//! Tracked vars files give a `Secret` field a reference or nothing, never a
//! literal (`admin_users.default_password`).

use std::path::PathBuf;
use std::process::Command;

use telepatch::vars;
use tp_roles_base_test::vars::Vars;

fn tracked(pathspecs: &[&str]) -> Vec<PathBuf> {
    let out = Command::new("git")
        .arg("ls-files")
        .arg("-z")
        .args(pathspecs)
        .output()
        .expect("git ls-files");
    assert!(out.status.success(), "git ls-files failed");
    out.stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| PathBuf::from(String::from_utf8_lossy(p).into_owned()))
        .collect()
}

#[test]
fn tracked_vars_have_no_secret_literals() {
    let hits = vars::secret_literals::<Vars>(&tracked(&["vars"])).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        hits.is_empty(),
        "secret literals in tracked files: {hits:?}"
    );
}

/// The shipped vars files are checked by name, so they are covered before
/// `git ls-files` lists them (a fresh repo tracks nothing).
#[test]
fn the_shipped_vars_files_hold_no_secret_literal() {
    let files = [
        PathBuf::from("vars/cuda.toml"),
        PathBuf::from("vars/hashicorp_packer.toml"),
    ];
    let hits = vars::secret_literals::<Vars>(&files).unwrap_or_else(|e| panic!("{e}"));
    assert!(hits.is_empty(), "secret literals: {hits:?}");
}

/// The check still refuses a literal beside the reference form.
#[test]
fn a_literal_default_password_is_still_refused() {
    let dir = std::env::temp_dir().join(format!("tp-secret-lit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("lit.toml");
    std::fs::write(&f, "default_password = \"not-a-real-hash\"\n").unwrap();
    let hits = vars::secret_literals::<Vars>(&[f]).unwrap_or_else(|e| panic!("{e}"));
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(!hits[0].contains("not-a-real-hash"), "{hits:?}");
}
