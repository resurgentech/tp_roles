//! One test playbook per role, named after the role. telepatch's
//! `scripts/harness/test-vm.sh` and the VM oracle run them (`tp-roles-base run <role>`). They are not in
//! any YAML: the four that had Ansible cases (`cuda`, `root_user`,
//! `hashicorp_packer`, `systemd_time`) were `<site>_<role>` in a site's repo.

use telepatch::{Host, Playbook, PlaybookFuture, TraceError};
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
        Playbook::new("admin_users", admin_users_entry),
        Playbook::new("root_user", root_user_entry),
        Playbook::new("dev_common", dev_common_entry),
        Playbook::new("src_repos", src_repos_entry),
        Playbook::new("kernel_build", kernel_build_entry),
        Playbook::new("docker", docker_entry),
        Playbook::new("vm_server", vm_server_entry),
        Playbook::new("hashicorp_packer", hashicorp_packer_entry),
        Playbook::new("rust_build", rust_build_entry),
        Playbook::new("rust_kernel", rust_kernel_entry),
        Playbook::new("tmux", tmux_entry),
        Playbook::new("systemd_time", systemd_time_entry),
        Playbook::new("cuda", cuda_entry),
        Playbook::new("node", node_entry),
        Playbook::new("golang", golang_entry),
    ]
}

fn admin_users_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { admin_users_pb(&h).await })
}

/// The `admin_users` role alone.
async fn admin_users_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    admin_users(h, &h.vars.admin_users).await
}

fn root_user_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { root_user_pb(&h).await })
}

/// The `root_user` role alone (oracle case `root_user`).
async fn root_user_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    root_user(h).await
}

fn dev_common_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { dev_common_pb(&h).await })
}

/// The `dev_common` role alone.
async fn dev_common_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    dev_common(h).await
}

fn src_repos_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { src_repos_pb(&h).await })
}

/// The `src_repos` role alone.
async fn src_repos_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    src_repos(h).await
}

fn kernel_build_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { kernel_build_pb(&h).await })
}

/// The `kernel_build` role alone.
async fn kernel_build_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    kernel_build(h).await
}

fn docker_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { docker_pb(&h).await })
}

/// The `docker` role alone.
async fn docker_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    docker(h, &h.vars.docker).await
}

fn vm_server_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { vm_server_pb(&h).await })
}

/// The `vm_server` role alone.
async fn vm_server_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    vm_server(h, &h.vars.vm_server).await
}

fn hashicorp_packer_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { hashicorp_packer_pb(&h).await })
}

/// `vm_server` then `hashicorp_packer` (oracle case `hashicorp_packer`): the
/// packer role relies on `vm_server` for the `kvm` and `libvirt` groups.
async fn hashicorp_packer_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    vm_server(h, &h.vars.vm_server).await?;
    hashicorp_packer(h, &h.vars.hashicorp_packer).await
}

fn rust_build_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { rust_build_pb(&h).await })
}

/// The `rust_build` role alone.
async fn rust_build_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    rust_build(h, &h.vars.rust_build).await
}

fn rust_kernel_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { rust_kernel_pb(&h).await })
}

/// The `rust_kernel` role alone.
async fn rust_kernel_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    rust_kernel(h, &h.vars.rust_kernel).await
}

fn tmux_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { tmux_pb(&h).await })
}

/// The `tmux` role alone.
async fn tmux_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    tmux(h).await
}

fn systemd_time_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { systemd_time_pb(&h).await })
}

/// The `systemd_time` role alone (oracle case `systemd_time`).
async fn systemd_time_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    systemd_time(h, &h.vars.systemd_time).await
}

fn cuda_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { cuda_pb(&h).await })
}

/// The `cuda` role alone, no reboot barrier (oracle case `cuda`; a site
/// places `h.reboot().if_pending()`).
async fn cuda_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    cuda(h, &h.vars.cuda).await
}

fn node_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { node_pb(&h).await })
}

/// The `node` role alone.
async fn node_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    node(h).await
}

fn golang_entry(h: Host<Vars>) -> PlaybookFuture {
    Box::pin(async move { golang_pb(&h).await })
}

/// The `golang` role alone.
async fn golang_pb(h: &Host<Vars>) -> Result<(), TraceError> {
    golang(h).await
}
