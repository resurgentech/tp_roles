# tp_roles

Shared machine-setup roles for [telepatch](https://github.com/resurgentech/telepatch):
the base roles that the playbooks of a site (such as `../tp_basic`) import.
telepatch is the engine, this is a library of roles for it, a site is the
playbooks that list them in order. The roles were ported from the
[ansible](https://github.com/resurgentech/ansible) repo, at the commit
in `conversion/SOURCE`.

## What is in it

```
crates/tp-roles-base/             the library: one module per role, tp_roles_base::docker::{docker, DockerVars}
  src/<role>.rs                   the role function, then its vars struct at the end of the file
  templates/                      askama templates the roles render (cuda_profile.sh, sudoers_dropin)
crates/tp-roles-base-test/        the test companion (publish = false), bin `tp-roles-base`
  src/vars.rs                     the test Vars: every role's struct, as a site's aggregate would hold them
  src/playbooks.rs                one test playbook per role, named after it
  vars/<role>.toml                vars of the oracle cases (cuda, hashicorp_packer, root_user, systemd_time)
  tests/plans.rs, plans/snapshots every role's plan on every supported distro, plus per-role focus tests
  tests/vars.rs, roles_registered.rs, hacks.rs, no_secret_literals.rs
conversion/SOURCE                 the ansible repo and commit the ports were made from; a role being ported keeps its YAML and understanding doc in conversion/ until it lands
scripts/check-conversion.sh       verifies conversion/ against SOURCE (and runs `tp check-understanding` on its docs)
scripts/site/                     this repo's config for the shared test harness (../telepatch/scripts/harness): site.sh, run.sh, oracle.cases, oracle-checks.sh
scripts/oracle-preseed/           per-case pre-seed scripts for the VM oracle (cuda, hashicorp_packer)
tests/oracle/intended/            intended differences of the oracle cases, one <case>.txt each
```

The 15 roles: `admin_users`, `cuda`, `dev_common`, `docker`, `golang`,
`hashicorp_packer`, `kernel_build`, `node`, `root_user`, `rust_build`,
`rust_kernel`, `src_repos`, `systemd_time`, `tmux`, `vm_server`.

A role is `#[role] pub fn name(h: &Host, vars: &NameVars)`: `&Host` names no
vars type, so the role takes the host of any site, and it takes its own vars
struct as an argument. A role that cannot fail has no result type; the four
whose own code can fail (`cuda`, `docker`, `hashicorp_packer`, `vm_server`)
return `Result<(), TraceError>`. The library depends on telepatch only (plus
askama and serde): no aggregate `Vars`, no playbook, no role groups. A site
holds the aggregate `Vars`, with each role's struct in a field named after
the role, and calls `rust_build(h, &h.vars.rust_build).await;`, or
`docker(h, &h.vars.docker).await?;` for a role that returns a `Result`.

Each role carries its understanding as comments: what the original was for,
which branches were kept, dropped or fixed, and why. The YAML it replaced is
gone (git history of `tp_basic`); `conversion/SOURCE` records the ansible
commit the ports were made from, and `just check-conversion` verifies the
directory against it (with no port in progress it holds only that header, as
now).

## Build and test

Rust stable, `tp`, `just`, and the `x86_64-unknown-linux-musl` target.
`../telepatch` is a sibling checkout: the workspace patches telepatch to it
(see `Cargo.toml`), and so does a site that depends on this one, so both
resolve one telepatch crate. `tp` is telepatch's command: with telepatch
checked out beside this repo,
`cargo install --locked --path ../telepatch/crates/tp` leaves it in cargo's
bin directory.

```
cargo test --workspace      # plan snapshots, per-role focus tests, vars, hacks scan
just lint                   # rustfmt and clippy, warnings denied
tp list                     # the test playbooks, one per role
tp plan tmux --distro rockylinux10   # one role's plan on one distro, nothing applied
just check-conversion
just test-oracle-selftest   # the oracle's self-tests: no VM, docker or network
```

The test companion is the site here, and `tp` finds it from anywhere in the
repo.

`cargo test` renders every role's test playbook against every supported
distro and compares with the snapshots under
`crates/tp-roles-base-test/tests/plans/snapshots/`, so a change to a role
shows up as a diff in the plan before anything is applied anywhere.

A site depends on the library by path:

```
tp-roles-base = { path = "../tp_roles/crates/tp-roles-base" }
```

## Proving the ports

Every ported role is held to the same standard: the original Ansible role
and the telepatch port must leave a machine in the same state. The
equivalence runner is the shared harness's `test-vm-oracle.sh`
(`../telepatch/scripts/harness`), run here with this repo's case table
(`scripts/site/oracle.cases`) and checks (`scripts/site/oracle-checks.sh`).
Outputs land under `build/`, gitignored.

**Ansible against telepatch on a VM** (`just test-vm-oracle`). Two fresh VMs
from the same image, one at a time: `ansible-playbook` from this machine
runs the original role on one, `build/tp-roles-base run --host` runs the
port on the other, and the two states are diffed by
`../telepatch/scripts/harness/lib/compare.sh`. Each side runs twice and both
passes are timed. Build the binary first (`just musl`: the recipe is
`tp build` and a copy).

```
just test-vm-oracle ubuntu2404 systemd_time
just test-vm-oracle ubuntu2404 root_user
just test-vm-oracle ubuntu2404 hashicorp_packer
just test-vm-oracle ubuntu2404 cuda
```

Each case is one role of the Ansible repo. The harness writes a wrapper
playbook into its export of the Ansible checkout (hosts `all`, the role), and
the telepatch side runs the companion's test playbook of the same name with
the case's vars file (`crates/tp-roles-base-test/vars/<role>.toml`). The
Ansible commit is the one in `conversion/SOURCE` (`ANSIBLE_SHA` overrides),
read from `../ansible`.

A case may have a pre-seed, `scripts/oracle-preseed/<case>.sh`, run as root
on both VMs before the pre-state capture: `cuda` installs `docker.io` (the
Ansible handler restarts docker), `hashicorp_packer` installs `vm_server`'s
packages (the Ansible `vm_server` is not run; its port is a rewrite, so the
pre-seed stands in for its groups). `cuda` overrides
the package lists to a small one on both sides (no driver, so no reboot; one
package from the archive).

`image-state.sh` (the harness's) captures the packages and, for every run,
the single-file sections `timezone`, `sshd`, `sudoers`, `units`, `grub`,
`groups` and `profile.d`.

**Intended differences.** Both sides are compared through `compare_captures`
(`../telepatch/scripts/harness/lib/compare.sh`). Where telepatch deliberately
differs from Ansible, `tests/oracle/intended/<case>.txt` (no file means an
exact match) lists it, one per line: `+<section>|<line>` when telepatch adds
the line, `-<section>|<line>` when it lacks it; `#` comments and blank lines
are allowed. The oracle merges the `+` lines into Ansible's capture and
removes the `-` lines, then runs the usual `diff -u` against telepatch's, so
a `+` line telepatch lacks still fails, as does a `-` line Ansible never had,
an unknown section, or any other difference. A line may be limited to some
distros with a bracketed list right before the sign,
`[rockylinux9,rockylinux10]-pip|pyaml` (see `tests/oracle/intended/README`).
Cases here: `root_user.txt`, `hashicorp_packer.txt` and `cuda.txt`;
`systemd_time` matches exactly.

The cases of `dev_base`, `dev_desktop_kept` and the docker oracle's
container cases are `../tp_basic`'s.

## License

MIT. See [LICENSE](LICENSE).
