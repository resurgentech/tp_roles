//! `#[role]` registers each role in the binary (telepatch `roles()`), which
//! `run --only` checks names against before any host is contacted. A library
//! whose crate a site references lists every role it defines, called or not.

use tp_roles_base_test::vars::Vars;

/// All 15 roles of `tp-roles-base` are registered, by name.
#[test]
fn roles_holds_every_base_role() {
    // Referencing each keeps its role linked into this test binary.
    let _ = tp_roles_base::admin_users::admin_users::<Vars>;
    let _ = tp_roles_base::root_user::root_user::<Vars>;
    let _ = tp_roles_base::dev_common::dev_common::<Vars>;
    let _ = tp_roles_base::src_repos::src_repos::<Vars>;
    let _ = tp_roles_base::kernel_build::kernel_build::<Vars>;
    let _ = tp_roles_base::docker::docker::<Vars>;
    let _ = tp_roles_base::vm_server::vm_server::<Vars>;
    let _ = tp_roles_base::hashicorp_packer::hashicorp_packer::<Vars>;
    let _ = tp_roles_base::rust_build::rust_build::<Vars>;
    let _ = tp_roles_base::rust_kernel::rust_kernel::<Vars>;
    let _ = tp_roles_base::tmux::tmux::<Vars>;
    let _ = tp_roles_base::systemd_time::systemd_time::<Vars>;
    let _ = tp_roles_base::cuda::cuda::<Vars>;
    let _ = tp_roles_base::node::node::<Vars>;
    let _ = tp_roles_base::golang::golang::<Vars>;
    let names = telepatch::roles();
    for r in [
        "admin_users",
        "root_user",
        "dev_common",
        "src_repos",
        "kernel_build",
        "docker",
        "vm_server",
        "hashicorp_packer",
        "rust_build",
        "rust_kernel",
        "tmux",
        "systemd_time",
        "cuda",
        "node",
        "golang",
    ] {
        assert!(names.contains(&r), "{r}");
    }
    assert_eq!(names.len(), 15, "{names:?}");
}

/// Each role has a test playbook named after it, and nothing else is one.
#[test]
fn one_test_playbook_per_role() {
    let mut pbs: Vec<String> = tp_roles_base_test::playbooks()
        .into_iter()
        .map(|p| p.name.to_string())
        .collect();
    pbs.sort();
    let mut roles: Vec<String> = telepatch::roles().iter().map(|r| r.to_string()).collect();
    roles.sort();
    assert_eq!(pbs, roles);
}

/// No library role reads a site's `Vars` (T176): each takes its own section
/// as an argument, so it is generic over the site's vars type.
#[test]
fn no_role_names_site_vars() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../tp-roles-base/src");
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let src = std::fs::read_to_string(&p).unwrap();
        for bad in ["h.vars", "crate::vars"] {
            for (i, l) in src.lines().enumerate() {
                // Doc and comment lines may name them.
                if l.trim_start().starts_with("//") {
                    continue;
                }
                assert!(!l.contains(bad), "{}:{}: {l}", p.display(), i + 1);
            }
        }
    }
}
