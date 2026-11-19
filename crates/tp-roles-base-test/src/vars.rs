//! The companion's test `Vars`: one section per role that reads vars, the
//! library's own structs. A site writes its own aggregate the same way (and
//! `tp_basic` does). A vars file is layered per section by
//! `telepatch::vars`: the role's `[section]`, then a top-level key of the
//! same name (every role with a field of that name), then the role's own
//! `Default`. Roles that read no vars have no section.

use serde::{Deserialize, Serialize};
use tp_roles_base::admin_users::AdminUsersVars;
use tp_roles_base::cuda::CudaVars;
use tp_roles_base::docker::DockerVars;
use tp_roles_base::hashicorp_packer::HashicorpPackerVars;
use tp_roles_base::rust_build::RustBuildVars;
use tp_roles_base::rust_kernel::RustKernelVars;
use tp_roles_base::systemd_time::SystemdTimeVars;
use tp_roles_base::vm_server::VmServerVars;

/// Roles with vars of their own. A role not listed reads none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Vars {
    pub admin_users: AdminUsersVars,
    pub docker: DockerVars,
    pub vm_server: VmServerVars,
    pub rust_kernel: RustKernelVars,
    pub rust_build: RustBuildVars,
    pub hashicorp_packer: HashicorpPackerVars,
    pub cuda: CudaVars,
    pub systemd_time: SystemdTimeVars,
}
