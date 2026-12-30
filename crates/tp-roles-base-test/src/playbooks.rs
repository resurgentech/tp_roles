//! One test playbook per role, named after the role. The companion's binary
//! runs one as `tp-roles-base run <role>`, and the comparison cases of
//! `tests/oracle/cases.json` each name one as their site side. They are not in
//! any YAML: the four that had Ansible cases (`cuda`, `root_user`,
//! `hashicorp_packer`, `systemd_time`) were `<site>_<role>` in a site's repo.

use telepatch::{Host, Playbook, TraceError, playbook};
use tp_roles_base::admin_users::admin_users;
use tp_roles_base::cuda::cuda;
use tp_roles_base::dev_common::dev_common;
use tp_roles_base::docker::docker;
use tp_roles_base::golang::golang;
use tp_roles_base::hashicorp_packer::hashicorp_packer;
use tp_roles_base::kernel_build::kernel_build;
use tp_roles_base::node::node;
use tp_roles_base::root_user::root_user;
use tp_roles_base::rust_build::rust_build;
use tp_roles_base::rust_kernel::rust_kernel;
use tp_roles_base::src_repos::src_repos;
use tp_roles_base::systemd_time::systemd_time;
use tp_roles_base::tmux::tmux;
use tp_roles_base::vm_server::vm_server;

use crate::vars::Vars;

/// Every test playbook, one per role of `tp-roles-base`.
pub fn all() -> Vec<Playbook<Vars>> {
    vec![
        Playbook::new("admin_users", admin_users_playbook),
        Playbook::new("root_user", root_user_playbook),
        Playbook::new("dev_common", dev_common_playbook),
        Playbook::new("src_repos", src_repos_playbook),
        Playbook::new("kernel_build", kernel_build_playbook),
        Playbook::new("docker", docker_playbook),
        Playbook::new("vm_server", vm_server_playbook),
        Playbook::new("hashicorp_packer", hashicorp_packer_playbook),
        Playbook::new("rust_build", rust_build_playbook),
        Playbook::new("rust_kernel", rust_kernel_playbook),
        Playbook::new("tmux", tmux_playbook),
        Playbook::new("systemd_time", systemd_time_playbook),
        Playbook::new("cuda", cuda_playbook),
        Playbook::new("node", node_playbook),
        Playbook::new("golang", golang_playbook),
    ]
}

/// The `admin_users` role alone.
#[playbook]
fn admin_users_playbook(h: &Host<Vars>) {
    admin_users(h, &h.vars.admin_users).await;
}

/// The `root_user` role alone (oracle case `root_user`).
#[playbook]
fn root_user_playbook(h: &Host<Vars>) {
    root_user(h).await;
}

/// The `dev_common` role alone.
#[playbook]
fn dev_common_playbook(h: &Host<Vars>) {
    dev_common(h).await;
}

/// The `src_repos` role alone.
#[playbook]
fn src_repos_playbook(h: &Host<Vars>) {
    src_repos(h).await;
}

/// The `kernel_build` role alone.
#[playbook]
fn kernel_build_playbook(h: &Host<Vars>) {
    kernel_build(h).await;
}

/// The `docker` role alone.
#[playbook]
fn docker_playbook(h: &Host<Vars>) -> Result<(), TraceError> {
    docker(h, &h.vars.docker).await?;
    Ok(())
}

/// The `vm_server` role alone.
#[playbook]
fn vm_server_playbook(h: &Host<Vars>) -> Result<(), TraceError> {
    vm_server(h, &h.vars.vm_server).await?;
    Ok(())
}

/// `vm_server` then `hashicorp_packer` (oracle case `hashicorp_packer`): the
/// packer role relies on `vm_server` for the `kvm` and `libvirt` groups.
#[playbook]
fn hashicorp_packer_playbook(h: &Host<Vars>) -> Result<(), TraceError> {
    vm_server(h, &h.vars.vm_server).await?;
    hashicorp_packer(h, &h.vars.hashicorp_packer).await?;
    Ok(())
}

/// The `rust_build` role alone.
#[playbook]
fn rust_build_playbook(h: &Host<Vars>) {
    rust_build(h, &h.vars.rust_build).await;
}

/// The `rust_kernel` role alone.
#[playbook]
fn rust_kernel_playbook(h: &Host<Vars>) {
    rust_kernel(h, &h.vars.rust_kernel).await;
}

/// The `tmux` role alone.
#[playbook]
fn tmux_playbook(h: &Host<Vars>) {
    tmux(h).await;
}

/// The `systemd_time` role alone (oracle case `systemd_time`).
#[playbook]
fn systemd_time_playbook(h: &Host<Vars>) {
    systemd_time(h, &h.vars.systemd_time).await;
}

/// The `cuda` role alone, no reboot barrier (oracle case `cuda`; a site
/// places `h.reboot().if_pending()`).
#[playbook]
fn cuda_playbook(h: &Host<Vars>) -> Result<(), TraceError> {
    cuda(h, &h.vars.cuda).await?;
    Ok(())
}

/// The `node` role alone.
#[playbook]
fn node_playbook(h: &Host<Vars>) {
    node(h).await;
}

/// The `golang` role alone.
#[playbook]
fn golang_playbook(h: &Host<Vars>) {
    golang(h).await;
}
