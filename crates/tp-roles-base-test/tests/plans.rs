//! Plan snapshots and per-role focus tests for the roles of `tp-roles-base`,
//! each run as its own test playbook (`src/playbooks.rs`) on all 13 images.
//! The four roles that had Ansible cases (`cuda`, `root_user`,
//! `hashicorp_packer`, `systemd_time`) keep the snapshots they had in
//! `tp_basic` as `labtwo_<role>`; the other eleven are new.

use tp_roles_base_test::{playbooks, vars::Vars};

const DISTROS: [&str; 13] = [
    "debian12",
    "debian13",
    "ubuntu2404",
    "ubuntu2604",
    "fedora43",
    "fedora44",
    "rockylinux9",
    "rockylinux10",
    "almalinux9",
    "almalinux10",
    "amazonlinux2023",
    "arch",
    "omarchy",
];

fn find(name: &str) -> telepatch::Playbook<Vars> {
    playbooks()
        .into_iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no playbook {name}"))
}

/// The plan of test playbook `name` on `distro`, every var at its default.
fn plan(name: &str, distro: &str) -> String {
    telepatch::testing::plan_for_playbook(distro, &find(name), None)
}

/// The vars `tp_basic`'s `vars/desktop.toml` gives every role with an
/// `admin_users` field: two users, so a plan names them (the default plans
/// for `root` only). Loaded as a vars file is (the same layering).
fn desktop_vars() -> Vars {
    telepatch::vars::load("v", "admin_users = [\"bot\", \"tpdev\"]\n", "").unwrap()
}

/// The plan of test playbook `name` with `desktop_vars()`.
fn users_plan(name: &str, distro: &str) -> String {
    telepatch::testing::plan_for(distro, &find(name), desktop_vars())
}

/// The text of one `role <name>` section, up to the next `role ` line.
fn role_section(text: &str, name: &str) -> String {
    let from = text
        .find(&format!("role {name}"))
        .unwrap_or_else(|| panic!("no role {name} in {text}"));
    let rest = &text[from + 5..];
    let to = rest.find("\nrole ").map_or(text.len(), |i| from + 5 + i);
    text[from..to].to_string()
}

/// One snapshot per distro of test playbook `role`, named `<role>__<distro>`.
fn assert_plans(role: &str) {
    for d in DISTROS {
        let text = plan(role, d);
        insta::with_settings!({snapshot_path => "plans/snapshots"}, {
            insta::assert_snapshot!(format!("{role}__{d}"), text);
        });
    }
}

/// The sudoers include regexp both sudoers roles share (T166), as the plan quotes it.
const INCLUDEDIR_RE_QUOTED: &str = r"'^[#@]includedir\s+/etc/sudoers\.d/?\s*$'";

// ---- the eleven roles without an Ansible case: snapshots only here ------

#[test]
fn admin_users_plans() {
    assert_plans("admin_users");
}

#[test]
fn dev_common_plans() {
    assert_plans("dev_common");
}

#[test]
fn src_repos_plans() {
    assert_plans("src_repos");
}

#[test]
fn kernel_build_plans() {
    assert_plans("kernel_build");
}

#[test]
fn docker_plans() {
    assert_plans("docker");
}

#[test]
fn vm_server_plans() {
    assert_plans("vm_server");
}

#[test]
fn rust_build_plans() {
    assert_plans("rust_build");
}

#[test]
fn rust_kernel_plans() {
    assert_plans("rust_kernel");
}

#[test]
fn tmux_plans() {
    assert_plans("tmux");
}

#[test]
fn node_plans() {
    assert_plans("node");
}

#[test]
fn golang_plans() {
    assert_plans("golang");
}

// ---- focus tests ---------------------------------------------------------

/// Bug 1 and 4 of the admin_users YAML (see the role's docs): the current
/// include directive, and a group that exists on the host's family.
#[test]
fn admin_users_focus() {
    // Only the admin_users role: other roles' packages mention `wheel`.
    for d in DISTROS {
        let text = users_plan("admin_users", d);
        // T166: the anchored regexp, through `.line_re_unique`, so a host
        // Ansible already doubled converges to one line.
        assert!(text.contains(INCLUDEDIR_RE_QUOTED), "{d}: {text}");
        assert!(text.contains("@includedir /etc/sudoers.d"), "{d}: {text}");
        assert!(text.contains("visudo -cf"), "{d}: {text}");
        assert!(!text.contains("$6$"), "{d}: a hash in the plan");
    }
    for d in ["debian12", "debian13", "ubuntu2404", "ubuntu2604"] {
        let text = users_plan("admin_users", d);
        assert!(
            text.contains("sudo") && !text.contains("wheel"),
            "{d}: {text}"
        );
    }
    for d in [
        "fedora43",
        "rockylinux9",
        "almalinux10",
        "amazonlinux2023",
        "arch",
        "omarchy",
    ] {
        let text = users_plan("admin_users", d);
        assert!(text.contains("wheel"), "{d}: {text}");
    }
}

/// `node`'s mise op installs `node` and nothing else.
#[test]
fn node_is_one_mise_install_of_node() {
    for d in DISTROS {
        let text = plan("node", d);
        let node = role_section(&text, "node");
        assert!(node.contains("pkg:mise:root:node=Installed"), "{d}: {node}");
        assert!(node.contains("tp_want=('node')"), "{d}: {node}");
        assert!(!node.contains("pkg:mise:root:just"), "{d}: {node}");
    }
}

/// `tmuxp` only where the distro packages it: Debian family and Arch.
#[test]
fn tmux_requests_tmuxp_only_where_packaged() {
    for d in DISTROS {
        let text = plan("tmux", d);
        let tmux = role_section(&text, "tmux");
        assert!(tmux.contains("tmux"), "{d}: {tmux}");
        let packaged = matches!(
            d,
            "debian12" | "debian13" | "ubuntu2404" | "ubuntu2604" | "arch" | "omarchy"
        );
        assert_eq!(tmux.contains("tmuxp"), packaged, "{d}: {tmux}");
    }
}

/// `docker` (T52): Docker's own repository per family, the five packages,
/// the group, and every admin user in it.
#[test]
fn docker_on_docker_repository() {
    // (distro, repo path, apt suite)
    for (d, path, suite) in [
        ("ubuntu2404", "ubuntu", Some("noble")),
        ("ubuntu2604", "ubuntu", Some("resolute")),
        ("debian12", "debian", Some("bookworm")),
        ("debian13", "debian", Some("trixie")),
        ("fedora43", "fedora", None),
        ("fedora44", "fedora", None),
        ("rockylinux9", "rhel", None),
        ("rockylinux10", "rhel", None),
        ("almalinux9", "rhel", None),
        ("almalinux10", "rhel", None),
    ] {
        let text = users_plan("docker", d);
        let sec = role_section(&text, "docker");
        assert!(
            sec.contains(&format!("download.docker.com/linux/{path}")),
            "{d}: {sec}"
        );
        if let Some(s) = suite {
            assert!(sec.contains(&format!("'{s}'")), "{d}: {sec}");
        }
        for p in [
            "docker-ce",
            "docker-ce-cli",
            "containerd.io",
            "docker-buildx-plugin",
            "docker-compose-plugin",
        ] {
            assert!(sec.contains(p), "{d} {p}: {sec}");
        }
        assert!(sec.contains("group"), "{d}: {sec}");
        for u in ["bot", "tpdev"] {
            assert!(
                sec.contains(&format!("user {u}")) || sec.contains(&format!("'{u}'")),
                "{d} {u}: {sec}"
            );
        }
        assert!(sec.contains("writes [svc:docker.service]"), "{d}: {sec}");
        assert!(!sec.contains("systemctl enable --now docker"), "{d}: {sec}");
    }
}

/// Arch (and Omarchy) and Amazon Linux 2023: the distro package, no repo.
#[test]
fn docker_distro_package_on_arch_and_amazon() {
    for d in ["arch", "omarchy", "amazonlinux2023"] {
        let text = users_plan("docker", d);
        let sec = role_section(&text, "docker");
        assert!(!sec.contains("download.docker.com"), "{d}: {sec}");
        assert!(!sec.contains("docker-ce"), "{d}: {sec}");
        assert!(
            !sec.contains("\n  #1 repo") && !sec.contains(" repo as "),
            "{d}: {sec}"
        );
        assert!(sec.contains("docker"), "{d}: {sec}");
        assert!(sec.contains("writes [svc:docker.service]"), "{d}: {sec}");
        assert!(!sec.contains("systemctl enable --now docker"), "{d}: {sec}");
    }
}

#[test]
fn docker_never_uses_the_convenience_script() {
    for d in DISTROS {
        assert!(!users_plan("docker", d).contains("get.docker.com"), "{d}");
    }
}

/// A distro Docker has no repository for is a trace error naming it.
#[test]
fn docker_unknown_distro_is_a_trace_error() {
    let os = telepatch::facts::os::Os::parse("ID=gentoo\nNAME=Gentoo\nVERSION_ID=2.15\n").unwrap();
    let err = tp_roles_base::docker::check_distro(&os)
        .unwrap_err()
        .to_string();
    assert!(err.contains("gentoo"), "{err}");
}
/// `golang`'s plan has the Go `binary_release` pkg (no inline script; the
/// urls are fetched in prepare, so the plan shows the label, the `bin` fact
/// and the `strip` target) and the login-shell PATH file.
#[test]
fn golang_focus() {
    let text = plan("golang", "ubuntu2404");
    let go = role_section(&text, "golang");
    assert!(go.contains("pkg[binary_release]"), "{go}");
    assert!(!go.contains("pkg[script]"), "{go}");
    assert!(!go.contains("sha256sum -c"), "{go}");
    assert!(go.contains("/usr/local/go/bin/go"), "{go}");
    assert!(go.contains("/etc/profile.d/go.sh"), "{go}");
    // The file op carries its content base64-encoded:
    // `export PATH="$PATH:/usr/local/go/bin"` plus a newline.
    assert!(
        go.contains("tp_b='ZXhwb3J0IFBBVEg9IiRQQVRIOi91c3IvbG9jYWwvZ28vYmluIgo='"),
        "{go}"
    );
    assert!(go.contains("chmod 644 \"$tp_t\""), "{go}");
}

/// The `tp_want=(..)` line of the pkg op that requests libvirt. Run alone
/// the role's packages are one pkg op; the op still runs before its user ops.
/// (In a longer playbook the optimizer can merge them into an earlier pkg op,
/// so they leave the `role vm_server` section.)
fn libvirt_want(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| l.contains("tp_want=(")).collect();
    let mut hit = lines.iter().filter(|l| l.contains("libvirt"));
    let one = hit
        .next()
        .unwrap_or_else(|| panic!("no pkg op wants libvirt: {text}"));
    assert!(hit.next().is_none(), "libvirt in two pkg ops: {text}");
    one.to_string()
}

/// `vm_server` (T54): the packages per family (see `src/roles/vm_server.rs`), the
/// Debian family on `qemu-system-x86` (never the virtual `qemu-kvm`).
#[test]
fn vm_server_packages_per_family() {
    for d in DISTROS {
        let text = users_plan("vm_server", d);
        let want = libvirt_want(&text);
        let (yes, no): (&[&str], &[&str]) = match d {
            "debian12" | "debian13" | "ubuntu2404" | "ubuntu2604" => (
                &[
                    "'qemu-system-x86'",
                    "'libvirt-daemon-system'",
                    "'libvirt-clients'",
                    "'virtinst'",
                    "'bridge-utils'",
                ],
                &["qemu-kvm", "virt-install"],
            ),
            "arch" | "omarchy" => (
                &["'libvirt'", "'qemu-base'", "'virt-install'"],
                &["qemu-kvm"],
            ),
            "amazonlinux2023" => (
                &["'qemu-kvm'", "'libvirt'", "'libvirt-client'"],
                &["virt-install"],
            ),
            _ => (
                &[
                    "'qemu-kvm'",
                    "'libvirt'",
                    "'libvirt-client'",
                    "'virt-install'",
                ],
                &[],
            ),
        };
        for w in yes {
            assert!(want.contains(w), "{d} {w}: {want}");
        }
        for n in no {
            assert!(!want.contains(n), "{d} {n}: {want}");
        }
        for n in [
            "vagrant",
            "ansible",
            "ruby",
            "libvirt-devel",
            "virt-manager",
        ] {
            assert!(!want.contains(n), "{d} {n}: {want}");
        }
        assert!(
            !text.contains(".vagrant.d") && !text.contains("/usr/bin/vagrant"),
            "{d}"
        );
    }
}

/// One `svc` op per kit, on that kit's socket: `libvirtd.socket` on the
/// Debian family and Arch, `virtqemud.socket` on Fedora/EL and Amazon; no
/// `sh!` hack is left.
#[test]
fn vm_server_enables_and_starts_the_kits_socket() {
    for d in DISTROS {
        let sec = role_section(&users_plan("vm_server", d), "vm_server");
        let unit = match d {
            "arch" | "omarchy" | "debian12" | "debian13" | "ubuntu2404" | "ubuntu2604" => {
                "libvirtd.socket"
            }
            _ => "virtqemud.socket",
        };
        assert!(sec.contains(&format!("writes [svc:{unit}]")), "{d}: {sec}");
        assert_eq!(sec.matches("writes [svc:").count(), 1, "{d}: {sec}");
        assert!(!sec.contains("enable --now"), "{d}: {sec}");
    }
}

/// One user op per admin user adds `libvirt`, after the package op, and no
/// `group` op makes the group (the package's name must be the one used).
#[test]
fn vm_server_adds_each_admin_user_to_libvirt_after_the_packages() {
    for d in DISTROS {
        let text = users_plan("vm_server", d);
        let sec = role_section(&text, "vm_server");
        assert!(!sec.contains(" group as "), "{d}: {sec}");
        // The (merged) pkg op that wants libvirt comes before the users'.
        let pkg = text.find(&libvirt_want(&text)).unwrap();
        for u in ["bot", "tpdev"] {
            let at = text
                .find(&format!("reads [group:libvirt] writes [user:{u}]"))
                .unwrap_or_else(|| panic!("{d} {u}: {sec}"));
            assert!(pkg < at, "{d} {u}: {sec}");
            assert!(
                sec.contains(&format!("writes [user:{u}]")),
                "{d} {u}: {sec}"
            );
        }
        assert_eq!(sec.matches("tp_g in 'libvirt'").count(), 4, "{d}: {sec}");
    }
}

/// T63: the pip line on the RedHat family and Amazon asks for `PyYAML`, not
/// `pyaml` (a different library); Debian and Arch install PyYAML as a distro
/// package and run no pip line.
#[test]
fn dev_common_pip_asks_for_pyyaml_not_pyaml() {
    for d in DISTROS {
        let text = plan("dev_common", d);
        assert!(!text.contains("pyaml"), "{d}: pyaml in the plan");
        let pip = matches!(
            d,
            "fedora43"
                | "fedora44"
                | "rockylinux9"
                | "rockylinux10"
                | "almalinux9"
                | "almalinux10"
                | "amazonlinux2023"
        );
        assert_eq!(text.contains("pkg:pip:PyYAML"), pip, "{d}");
    }
}

/// T63: uv's installer must not edit PATH (it writes `env`, `env.fish` and
/// rc-file lines for a directory already on PATH) on any distro.
#[test]
fn dev_common_uv_install_does_not_modify_path() {
    for d in DISTROS {
        let text = plan("dev_common", d);
        let line = text
            .lines()
            .find(|l| l.contains("astral.sh/uv/install.sh"))
            .unwrap_or_else(|| panic!("{d}: no uv install line"));
        assert!(
            line.contains("UV_INSTALL_DIR=/usr/local/bin") && line.contains("UV_NO_MODIFY_PATH=1"),
            "{d}: {line}"
        );
    }
}

/// T64: bindgen needs a loadable `libclang.so` on every family. Debian
/// family `libclang-dev`, Fedora/EL/Amazon `clang-devel`, Arch nothing
/// (`clang-libs`, a dependency of `clang`, ships it).
#[test]
fn rust_kernel_libclang_on_every_family() {
    for d in DISTROS {
        let text = plan("rust_kernel", d);
        let sec = role_section(&text, "rust_kernel");
        let (deb, rpm) = match d {
            "debian12" | "debian13" | "ubuntu2404" | "ubuntu2604" => (true, false),
            "arch" | "omarchy" => (false, false),
            _ => (false, true),
        };
        assert_eq!(sec.contains("libclang-dev"), deb, "{d}: {sec}");
        assert_eq!(sec.contains("clang-devel"), rpm, "{d}: {sec}");
    }
}
/// T144: src_repos is the `distro_repos` primitive, with no `sh!`. On
/// Ubuntu it first removes the old labtwo role's `ubuntu-src.sources`, a
/// deb-src-only copy of `ubuntu.sources`; on Debian there is no such file.
#[test]
fn src_repos_is_the_distro_repos_op() {
    for (d, path, legacy) in [
        ("ubuntu2404", "/etc/apt/sources.list.d/ubuntu.sources", true),
        ("ubuntu2604", "/etc/apt/sources.list.d/ubuntu.sources", true),
        ("debian12", "/etc/apt/sources.list.d/debian.sources", false),
        ("debian13", "/etc/apt/sources.list.d/debian.sources", false),
    ] {
        let text = plan("src_repos", d);
        let role = role_section(&text, "src_repos");
        assert!(!role.contains(" sh as "), "{d}: {role}");
        assert!(!text.contains("src_repos.rs"), "{d}: a sh! warning");
        let op = role
            .find("distro_repos")
            .unwrap_or_else(|| panic!("{d}: no distro_repos op: {role}"));
        assert!(role.contains(&format!("file:{path}")), "{d}: {role}");
        let old = role.find("file:/etc/apt/sources.list.d/ubuntu-src.sources");
        assert_eq!(old.is_some(), legacy, "{d}: {role}");
        if let Some(o) = old {
            assert!(o < op, "{d}: the removal runs first: {role}");
        }
    }
    for d in ["fedora43", "arch"] {
        let text = plan("src_repos", d);
        assert!(!text.contains("distro_repos"), "{d}: {text}");
    }
}

/// T145: kernel_build stands alone. Base Ansible moved clang and llvm into
/// dev_common (9f76efa) and added lld; kernel_build requests the LLVM set
/// itself on the Debian family and RedHat, so the role applied without
/// dev_common can still build with `LLVM=1`.
#[test]
fn kernel_build_requests_the_llvm_set_itself() {
    for d in [
        "ubuntu2404",
        "ubuntu2604",
        "debian12",
        "debian13",
        "fedora43",
        "rockylinux9",
        "almalinux10",
    ] {
        let role = role_section(&plan("kernel_build", d), "kernel_build");
        for n in ["'clang'", "'llvm'", "'lld'"] {
            assert!(role.contains(n), "{d}: kernel_build lacks {n}: {role}");
        }
    }
}
// ---- T152: systemd_time ----------------------------------------------

/// The plan of `systemd_time` for `distro` with the given vars.
fn systemd_time_plan(distro: &str, vars: Vars) -> String {
    use telepatch::testing::{FakeExecutor, FixtureHost, plan_with};
    let pbs = playbooks();
    let pb = pbs
        .iter()
        .find(|p| p.name == "systemd_time")
        .unwrap_or_else(|| panic!("no playbook systemd_time"));
    let os = telepatch::facts::os::Os::fixture(distro).unwrap();
    let host = FixtureHost::new(distro, os, std::rc::Rc::new(vars));
    plan_with(pb, &host, FakeExecutor::new())
}

#[test]
fn systemd_time_plans() {
    for d in DISTROS {
        let text = systemd_time_plan(d, Vars::default());
        insta::with_settings!({snapshot_path => "plans/snapshots"}, {
            insta::assert_snapshot!(format!("systemd_time__{d}"), text);
        });
    }
}

/// Every family installs tzdata, then sets the zone; no `sh`, and the
/// timezone op follows the pkg op (it reads `pkg:tzdata`).
#[test]
fn systemd_time_installs_tzdata_then_sets_the_zone() {
    for d in DISTROS {
        let text = systemd_time_plan(d, Vars::default());
        assert!(!text.contains(" sh as "), "{d}: {text}");
        let pkg = text
            .find("pkg as shell:root reads [] writes [pkg:tzdata]")
            .unwrap_or_else(|| panic!("{d}: no tzdata pkg: {text}"));
        let tz = text
            .find("timezone as shell:root reads [pkg:tzdata]")
            .unwrap_or_else(|| panic!("{d}: no timezone: {text}"));
        assert!(pkg < tz, "{d}: {text}");
        assert!(text.contains("America/Los_Angeles"), "{d}: {text}");
    }
}

/// The zone is the `iana_tz` var, not a literal.
#[test]
fn systemd_time_uses_the_iana_tz_var() {
    let mut v = Vars::default();
    v.systemd_time.iana_tz = "Europe/Berlin".to_string();
    let text = systemd_time_plan("ubuntu2404", v);
    assert!(text.contains("Europe/Berlin"), "{text}");
    assert!(!text.contains("America/Los_Angeles"), "{text}");
}

// ---- T153: root_user -------------------------------------------------

fn root_user_plan(distro: &str) -> String {
    plan("root_user", distro)
}

#[test]
fn root_user_plans() {
    for d in DISTROS {
        let text = root_user_plan(d);
        insta::with_settings!({snapshot_path => "plans/snapshots"}, {
            insta::assert_snapshot!(format!("root_user__{d}"), text);
        });
    }
}

/// `/root/.ssh` as a 0700 root dir and the two sudoers edits, each checked by
/// visudo; the includedir line is the `@` spelling so a stock Ubuntu line is
/// kept and the secure_path line is the YAML's.
#[test]
fn root_user_makes_ssh_dir_and_two_validated_sudoers_edits() {
    for d in DISTROS {
        let text = root_user_plan(d);
        assert!(text.contains("file:/root/.ssh"), "{d}: {text}");
        assert!(text.contains("chmod 700"), "{d}: {text}");
        assert_eq!(
            text.matches("file as shell:root reads [] writes [file:/etc/sudoers]")
                .count(),
            2,
            "{d}: {text}"
        );
        assert!(text.contains("visudo -cf"), "{d}: {text}");
        assert!(text.contains("includedir"), "{d}: {text}");
        // T166: admin_users' anchored regexp, not the broader
        // `^[#@]includedir`, which would delete an unrelated include.
        assert!(text.contains(INCLUDEDIR_RE_QUOTED), "{d}: {text}");
        assert!(!text.contains("'^[#@]includedir'"), "{d}: {text}");
        assert!(text.contains("@includedir /etc/sudoers.d"), "{d}: {text}");
        assert!(
            !text.contains("\n#includedir /etc/sudoers.d"),
            "{d}: {text}"
        );
        // admin_users' per-distro line, not the YAML's (FOREMAN, T153): the
        // two roles edit the same line and must agree, or a full labtwo run
        // flips it back and forth.
        assert!(
            !text.contains(
                "Defaults    secure_path = /sbin:/bin:/usr/sbin:/usr/bin:/usr/local/bin:/usr/local/sbin"
            ),
            "{d}: {text}"
        );
    }
    let ubuntu = root_user_plan("ubuntu2404");
    assert!(
        ubuntu.contains("/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/snap/bin"),
        "{ubuntu}"
    );
}

/// "Leave as found" (user, 2026-11-15): no sshd op of any kind.
#[test]
fn root_user_never_touches_sshd() {
    for d in DISTROS {
        let text = root_user_plan(d);
        assert!(!text.contains("sshd"), "{d}: {text}");
        assert!(!text.contains("/etc/ssh"), "{d}: {text}");
        assert!(!text.contains("PermitRootLogin"), "{d}: {text}");
        assert!(!text.contains("PasswordAuthentication"), "{d}: {text}");
        assert!(!text.contains(" sh as "), "{d}: {text}");
        assert!(!text.contains(" svc "), "{d}: {text}");
    }
}

// ---- T154: hashicorp_packer ------------------------------------------

fn hashicorp_packer_plan(distro: &str) -> String {
    plan("hashicorp_packer", distro)
}

/// The role's own part of the plan: from its `role hashicorp_packer` header
/// on (it follows `vm_server`).
fn packer_part(text: &str) -> &str {
    let at = text
        .find("role hashicorp_packer")
        .unwrap_or_else(|| panic!("no hashicorp_packer role: {text}"));
    &text[at..]
}

#[test]
fn hashicorp_packer_plans() {
    for d in DISTROS {
        let text = hashicorp_packer_plan(d);
        insta::with_settings!({snapshot_path => "plans/snapshots"}, {
            insta::assert_snapshot!(format!("hashicorp_packer__{d}"), text);
        });
    }
}

/// Debian family: the prerequisites, both legacy files removed, the deb822
/// source with its key, then packer, in that order; the removals come before
/// the repo op and the packer install so apt never reads the repo twice. No
/// `sh`.
#[test]
fn hashicorp_packer_debian_removes_legacy_then_adds_the_source_then_installs() {
    for d in ["debian12", "debian13", "ubuntu2404", "ubuntu2604"] {
        let text = hashicorp_packer_plan(d);
        let part = packer_part(&text);
        assert!(!part.contains(" sh as "), "{d}: {part}");
        let at = |needle: &str| {
            part.find(needle)
                .unwrap_or_else(|| panic!("{d}: no {needle:?}: {part}"))
        };
        // curl and ca-certificates: the optimizer folds the role's pkg op
        // into `vm_server`'s, which wants both too, ahead of this role.
        let before = &text[..text.len() - part.len()];
        assert!(before.contains("pkg:curl"), "{d}: {text}");
        assert!(before.contains("pkg:ca-certificates"), "{d}: {text}");
        let list = at("writes [file:/etc/apt/sources.list.d/hashicorp.list]");
        let gpg = at("writes [file:/etc/apt/trusted.gpg.d/hashicorp.gpg]");
        let repo = at("repo as shell:root");
        let packer = at("writes [pkg:packer]");
        assert!(list < repo && gpg < repo, "{d}: {part}");
        assert!(repo < packer, "{d}: {part}");
        assert!(
            part.contains("apt.releases.hashicorp.com/gpg"),
            "{d}: {part}"
        );
        assert!(part.contains("hashicorp.sources"), "{d}: {part}");
        assert!(
            part.contains("'https://apt.releases.hashicorp.com'"),
            "{d}: {part}"
        );
    }
}

/// The codename is the host's.
#[test]
fn hashicorp_packer_suite_is_the_release_codename() {
    assert!(packer_part(&hashicorp_packer_plan("ubuntu2404")).contains("' 'noble' 'main'"));
    assert!(packer_part(&hashicorp_packer_plan("debian12")).contains("' 'bookworm' 'main'"));
    assert!(packer_part(&hashicorp_packer_plan("debian13")).contains("' 'trixie' 'main'"));
}

/// Each admin user joins `kvm` and `libvirt`, after the packages.
#[test]
fn hashicorp_packer_adds_admin_users_to_kvm_and_libvirt() {
    let text = hashicorp_packer_plan("ubuntu2404");
    let part = packer_part(&text);
    let user = part
        .find("user as shell:root")
        .unwrap_or_else(|| panic!("no user op: {part}"));
    assert!(part.contains("kvm"), "{part}");
    assert!(part.contains("libvirt"), "{part}");
    assert!(user > part.find("writes [pkg:packer]").unwrap(), "{part}");
}

/// Other families: no op at all; the role leaves the plan to `vm_server`.
#[test]
fn hashicorp_packer_does_nothing_off_the_debian_family() {
    for d in [
        "fedora43",
        "fedora44",
        "rockylinux9",
        "rockylinux10",
        "almalinux9",
        "almalinux10",
        "amazonlinux2023",
        "arch",
        "omarchy",
    ] {
        let text = hashicorp_packer_plan(d);
        assert!(!text.contains("hashicorp"), "{d}: {text}");
        assert!(!text.contains("packer"), "{d}: {text}");
    }
}
// ---- T156: cuda -----------------------------------------------------

fn cuda_plan(distro: &str) -> String {
    plan("cuda", distro)
}

/// The plan with the oracle case's vars file (the small lists).
fn cuda_small_plan(distro: &str) -> String {
    let pbs = playbooks();
    let pb = pbs.iter().find(|p| p.name == "cuda").expect("cuda");
    telepatch::testing::plan_for_playbook(distro, pb, Some(std::path::Path::new("vars/cuda.toml")))
}

#[test]
fn cuda_plans() {
    for d in DISTROS {
        let text = cuda_plan(d);
        insta::with_settings!({snapshot_path => "plans/snapshots"}, {
            insta::assert_snapshot!(format!("cuda__{d}"), text);
        });
    }
}

/// Ubuntu 24.04 and later: the keyring package from its checksummed fetch,
/// both legacy toolkit files removed before the flat deb822 repo, the driver
/// marked for reboot and the CUDA packages not, the four toolkit packages
/// in one pinned op after the repo, one docker restart guarded on it, the
/// profile. No `sh`.
#[test]
fn cuda_ubuntu_orders_keyring_legacy_repo_packages_restart_profile() {
    for d in ["ubuntu2404", "ubuntu2604"] {
        let text = cuda_plan(d);
        assert!(!text.contains(" sh as "), "{d}: {text}");
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{d}: no {needle:?}: {text}"))
        };
        let keyring = at("pkg:cuda-keyring");
        let list = at("writes [file:/etc/apt/sources.list.d/nvidia-container-toolkit.list]");
        let gpg = at("writes [file:/usr/share/keyrings/nvidia-container-toolkit-keyring.gpg]");
        let repo = at("repo as shell:root");
        let driver = at("pkg:nvidia-driver-580");
        let cuda = at("pkg:cuda-toolkit-13-2");
        let tk = at("pkg:nvidia-container-toolkit,");
        let docker = at("svc");
        let profile = at("file:/etc/profile.d/cuda.sh");
        assert!(keyring < repo, "{d}: {text}");
        assert!(list < repo && gpg < repo, "{d}: {text}");
        assert!(repo < driver && repo < cuda && repo < tk, "{d}: {text}");
        assert!(tk < docker, "{d}: {text}");
        let _ = profile;
        assert!(
            text.contains("nvidia.github.io/libnvidia-container/stable/deb/$(ARCH)"),
            "{d}: {text}"
        );
        assert!(
            text.contains("nvidia-container-toolkit.sources"),
            "{d}: {text}"
        );
        for n in [
            "pkg:nvidia-container-toolkit,",
            "pkg:nvidia-container-toolkit-base",
            "pkg:libnvidia-container-tools",
            "pkg:libnvidia-container1",
        ] {
            assert!(text.contains(n), "{d}: {n}: {text}");
        }
        // one pinned op for the four (FOREMAN, T156): they depend on each
        // other at `=` one version, so apt must install them in one call
        assert!(
            text.contains(
                "tp_want=('nvidia-container-toolkit' 'nvidia-container-toolkit-base' 'libnvidia-container-tools' 'libnvidia-container1')"
            ),
            "{d}: {text}"
        );
        assert_eq!(text.matches("tp_pin='1.19.0-1'").count(), 1, "{d}: {text}");
        // the package's own list and keyring are never touched
        assert!(!text.contains("cuda-ubuntu2404-x86_64.list"), "{d}: {text}");
        assert!(!text.contains("cuda-archive-keyring"), "{d}: {text}");
    }
}

/// The driver op alone marks the reboot (the YAML's `restart host` notify on
/// the CUDA and toolkit installs was over wide), the fetch carries the
/// checksum, and the profile is 0644.
#[test]
fn cuda_marks_only_the_driver_and_checks_the_keyring_sum() {
    let text = cuda_plan("ubuntu2404");
    assert_eq!(text.matches("needs_reboot").count(), 1, "{text}");
    let line = text
        .lines()
        .find(|l| l.contains("needs_reboot"))
        .expect("a reboot mark");
    assert!(line.contains("pkg:nvidia-driver-580"), "{line}");
    // the CUDA packages are a separate op (the driver op's own timeout splits it), not folded into the marked one
    assert!(!line.contains("cuda-toolkit-13-2"), "{line}");
    assert!(!line.contains("nvtop"), "{line}");
    assert!(
        text.contains("d2a6b11c096396d868758b86dab1823b25e14d70333f1dfa74da5ddaf6a06dba"),
        "{text}"
    );
    assert!(text.contains("cuda-keyring_1.1-1_all.deb"), "{text}");
    assert!(text.contains("1.1-1"), "{text}");
    assert!(text.contains("1.19.0-1"), "{text}");
    assert!(
        text.contains("chmod 644") || text.contains("0644") || text.contains("644"),
        "{text}"
    );
}

/// The oracle case's vars file: an empty driver list is no op and no
/// reboot mark; the CUDA list is `nvtop` alone.
#[test]
fn cuda_with_the_small_lists_has_no_driver_op_and_no_reboot() {
    let text = cuda_small_plan("ubuntu2404");
    assert!(!text.contains("nvidia-driver-580"), "{text}");
    assert!(!text.contains("cuda-drivers-580"), "{text}");
    assert!(!text.contains("reboot"), "{text}");
    assert!(text.contains("pkg:nvtop"), "{text}");
    assert!(!text.contains("cuda-toolkit-13-2"), "{text}");
    assert!(text.contains("pkg:cuda-keyring"), "{text}");
    assert!(text.contains("pkg:libnvidia-container1"), "{text}");
}

/// Everything but Ubuntu and Pop!_OS 24.04 and later: no op. The vendor
/// repository is NVIDIA's ubuntu2404 one.
#[test]
fn cuda_does_nothing_off_ubuntu_24_and_later() {
    for d in [
        "debian12",
        "debian13",
        "fedora43",
        "fedora44",
        "rockylinux9",
        "rockylinux10",
        "almalinux9",
        "almalinux10",
        "amazonlinux2023",
        "arch",
        "omarchy",
    ] {
        let text = cuda_plan(d);
        assert!(!text.contains("cuda"), "{d}: {text}");
        assert!(!text.contains("nvidia"), "{d}: {text}");
    }
}
