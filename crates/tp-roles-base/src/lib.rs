//! tp-roles-base: machine-setup roles for telepatch, one module each.
//!
//! A role is `#[role] pub async fn name<V>(h: &Host<V>, vars: &NameVars)`:
//! generic over the site's `Vars`, taking its own vars struct as an argument
//! (a site calls `docker(h, &h.vars.docker).await?`). Each role owns its vars
//! struct, which sits at the end of the role's file. A role that reads no
//! vars takes only `h`. The library has no aggregate `Vars`, no playbook and
//! no role groups: each site lists its roles in order. The roles' plans are
//! snapshotted in the test companion, `tp-roles-base-test`.

pub mod admin_users;
pub mod cuda;
pub mod dev_common;
pub mod docker;
pub mod golang;
pub mod hashicorp_packer;
pub mod kernel_build;
pub mod node;
pub mod root_user;
pub mod rust_build;
pub mod rust_kernel;
pub mod src_repos;
pub mod systemd_time;
pub mod tmux;
pub mod vm_server;

/// The default `admin_users` of every role that has the field: the
/// container user. Ansible's default is `["{{ ansible_user }}"]`; container
/// builds run as root.
pub fn root_only() -> Vec<String> {
    vec!["root".to_string()]
}
