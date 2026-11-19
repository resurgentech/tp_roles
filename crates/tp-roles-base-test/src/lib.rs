//! The test companion of `tp-roles-base`: the library's roles run as plain
//! playbooks, one per role, over a test-only `Vars`. It exists so the
//! library owns the plan snapshots and the VM and container tests of its
//! roles; a site (`tp_basic` or a private one) tests only its own playbooks.
//! The binary is `tp-roles-base`.

pub mod playbooks;
pub mod vars;

use telepatch::Playbook;
use vars::Vars;

/// Every test playbook, by name: one per role, named after it.
pub fn playbooks() -> Vec<Playbook<Vars>> {
    playbooks::all()
}
