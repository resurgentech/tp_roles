//! The comparison cases of `tests/oracle/cases.json`, the file that
//! `just test-compare` gives to telepatch's case-file runner. Held here with
//! no machine: the file is the four cases as they are meant to be, each
//! case's playbook is one of the companion's, every file a case names is
//! there, the commit is the one in `conversion/SOURCE`, each differences
//! file is a list of entries that each give a reason, and where the Ansible
//! side of a case gets a value as an extra var the site's vars file gives the
//! same value. Nothing is run and nothing is written.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The case file, from the repo's top directory, where the runner is started.
const CASE_FILE: &str = "tests/oracle/cases.json";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of the file at `path`, a path from the repo's top directory.
fn read(path: &str) -> String {
    let file = repo_root().join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn case_file() -> Value {
    serde_json::from_str(&read(CASE_FILE)).unwrap_or_else(|e| panic!("{CASE_FILE}: {e}"))
}

/// The cases, in the file's order.
fn cases() -> Vec<Value> {
    case_file()["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("{CASE_FILE}: cases is not a list"))
        .clone()
}

/// The name of a case: every case has one.
fn name(case: &Value) -> &str {
    case["name"]
        .as_str()
        .unwrap_or_else(|| panic!("{CASE_FILE}: a case has no name: {case}"))
}

/// The case of that name.
fn case(wanted: &str) -> Value {
    cases()
        .into_iter()
        .find(|c| name(c) == wanted)
        .unwrap_or_else(|| panic!("{CASE_FILE}: no case {wanted}"))
}

/// The file is the commit and the cases, and the cases are these four, each
/// with these keys and no other: one role of the Ansible source against the
/// companion's playbook of the same name, with the companion's vars file. A
/// case with nothing to say for a key leaves the key out.
#[test]
fn the_file_holds_the_four_cases_as_they_are_meant() {
    let vars = "crates/tp-roles-base-test/vars";
    let wanted = [
        json!({
            "name": "systemd_time",
            "playbook": "systemd_time",
            "vars": format!("{vars}/systemd_time.toml"),
            "ansible": {"roles": ["systemd_time"], "play": "systemd_time"},
            "inventory_dir": "inventories",
            "extra_vars": {"iana_tz": "America/Los_Angeles"},
            "distro": "ubuntu2404"
        }),
        json!({
            "name": "root_user",
            "playbook": "root_user",
            "vars": format!("{vars}/root_user.toml"),
            "ansible": {"roles": ["root_user"], "play": "root_user"},
            "inventory_dir": "inventories",
            "differences": "tests/oracle/intended/root_user.json",
            "distro": "ubuntu2404"
        }),
        // The Ansible side runs the one role: the pre-seed stands in for
        // `vm_server`, which the site's playbook runs first.
        json!({
            "name": "hashicorp_packer",
            "playbook": "hashicorp_packer",
            "vars": format!("{vars}/hashicorp_packer.toml"),
            "ansible": {"roles": ["hashicorp_packer"], "play": "hashicorp_packer"},
            "inventory_dir": "inventories",
            "extra_vars": {"admin_users": ["bot"]},
            "pre_seed": "scripts/oracle-preseed/hashicorp_packer.sh",
            "differences": "tests/oracle/intended/hashicorp_packer.json",
            "distro": "ubuntu2404"
        }),
        // The small lists: no driver, and one package from the archive.
        json!({
            "name": "cuda",
            "playbook": "cuda",
            "vars": format!("{vars}/cuda.toml"),
            "ansible": {"roles": ["cuda"], "play": "cuda"},
            "inventory_dir": "inventories",
            "extra_vars": {"nvidia_driver_packages": [], "cuda_packages": ["nvtop"]},
            "pre_seed": "scripts/oracle-preseed/cuda.sh",
            "differences": "tests/oracle/intended/cuda.json",
            "distro": "ubuntu2404"
        }),
    ];

    let file = case_file();
    let keys: Vec<&str> = file
        .as_object()
        .unwrap_or_else(|| panic!("{CASE_FILE}: not a JSON object"))
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["ansible_commit", "cases"], "{CASE_FILE}: its keys");

    let got = cases();
    let names: Vec<&str> = got.iter().map(name).collect();
    let wanted_names: Vec<&str> = wanted.iter().map(name).collect();
    assert_eq!(names, wanted_names, "{CASE_FILE}: the cases, in order");
    for (got, wanted) in got.iter().zip(&wanted) {
        assert_eq!(got, wanted, "{CASE_FILE}: case {}", name(wanted));
    }
}

/// The site side of a case is `tp-roles-base run <playbook>`: the playbook is
/// one of the companion's.
#[test]
fn each_case_runs_a_playbook_of_the_companion() {
    let playbooks: Vec<String> = tp_roles_base_test::playbooks::all()
        .into_iter()
        .map(|p| p.name.to_string())
        .collect();
    let cases = cases();
    assert!(!cases.is_empty(), "{CASE_FILE}: no case");
    for case in &cases {
        let playbook = case["playbook"]
            .as_str()
            .unwrap_or_else(|| panic!("case {}: no playbook", name(case)));
        assert!(
            playbooks.iter().any(|p| p == playbook),
            "case {}: the companion has no playbook {playbook:?}; it has {playbooks:?}",
            name(case)
        );
    }
}

/// The vars file, the pre-seed script and the differences file of each case
/// are files of this repo, at the paths the case gives from its top
/// directory.
#[test]
fn every_file_a_case_names_is_there() {
    let root = repo_root();
    let mut named = 0;
    for case in &cases() {
        for key in ["vars", "pre_seed", "differences"] {
            let Some(value) = case.get(key) else {
                continue;
            };
            let path = value
                .as_str()
                .unwrap_or_else(|| panic!("case {}: {key} is not a path: {value}", name(case)));
            assert!(
                root.join(path).is_file(),
                "case {}: no file at {path}, its {key}",
                name(case)
            );
            named += 1;
        }
    }
    // Four vars files, two pre-seeds, three differences files.
    assert_eq!(named, 9, "{CASE_FILE}: the files its cases name");
}

/// The Ansible side of every case is the commit the ports were made from.
#[test]
fn the_commit_is_the_one_in_conversion_source() {
    let source = read("conversion/SOURCE");
    let commit = source
        .lines()
        .find_map(|l| l.strip_prefix("commit:"))
        .expect("conversion/SOURCE: no commit: line")
        .trim();
    assert_eq!(commit.len(), 40, "conversion/SOURCE: commit {commit:?}");
    assert_eq!(
        case_file()["ansible_commit"],
        json!(commit),
        "{CASE_FILE}: ansible_commit is not the commit of conversion/SOURCE"
    );
}

/// A differences file is a JSON list, and each entry says why the
/// difference is there.
#[test]
fn each_differences_file_is_a_list_of_entries_with_a_reason() {
    let mut files = 0;
    for case in &cases() {
        let Some(path) = case.get("differences").and_then(Value::as_str) else {
            continue;
        };
        let file: Value =
            serde_json::from_str(&read(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let entries = file
            .as_array()
            .unwrap_or_else(|| panic!("{path}: not a JSON list"));
        for (i, entry) in entries.iter().enumerate() {
            let why = entry.get("why").and_then(Value::as_str).unwrap_or_default();
            assert!(!why.trim().is_empty(), "{path}: entry {} has no why", i + 1);
        }
        files += 1;
    }
    assert_eq!(files, 3, "{CASE_FILE}: the cases with a differences file");
}

/// Ansible gets the login user of `hashicorp_packer` and the small lists of
/// `cuda` as extra vars, and the site gets them from the case's vars file:
/// each extra var is a line of that file, with the same value.
#[test]
fn the_vars_file_holds_what_the_extra_vars_give_ansible() {
    for wanted in ["hashicorp_packer", "cuda"] {
        let case = case(wanted);
        let path = case["vars"]
            .as_str()
            .unwrap_or_else(|| panic!("case {wanted}: no vars file"));
        let vars = read(path);
        let extra = case["extra_vars"]
            .as_object()
            .unwrap_or_else(|| panic!("case {wanted}: no extra vars"));
        assert!(!extra.is_empty(), "case {wanted}: no extra vars");
        for (key, value) in extra {
            let line = format!("{key} = {value}");
            assert!(
                vars.lines().any(|l| l == line),
                "case {wanted}: {path} has no line {line:?}, the extra var Ansible gets"
            );
        }
    }
}
