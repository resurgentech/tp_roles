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
scripts/oracle-preseed/           pre-seed scripts of the comparison cases (cuda, hashicorp_packer)
tests/oracle/cases.json           the comparison cases: Ansible against telepatch on fresh machines, one role each
tests/oracle/intended/            the written-down differences of the cases, one <case>.json each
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
just test-oracle-selftest   # the self-test of check-conversion.sh: no machine, docker or network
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
and the telepatch port must leave a machine in the same state. A comparison
shows it. It builds one fresh machine with Ansible and a second with
telepatch, captures what each one holds, and says whether the two are the
same. The comparisons of this repo are the cases of
`tests/oracle/cases.json`, and `harness-compare`, telepatch's case-file
runner, runs them.

A comparison needs:

- a machine provider at `tests/machine-provider`: a program of yours that
  hands out a fresh machine at each call. telepatch's README says what a
  provider is and how to put one in place. The path is gitignored.
- `ansible-playbook` and `harness-compare` on PATH. telepatch's README says
  how to get `harness-compare`.
- a checkout of the Ansible source that has the commit the case file names,
  named by `TP_ANSIBLE_REPO` in `.env` (`.env.example` shows it). Nothing is
  fetched, and the checkout is only read.
- `build/tp-roles-base`, the static binary of the test companion, from
  `just musl` (the recipe is `tp build` and a copy).

```
just test-compare               # every case, one after the other
just test-compare root_user     # one case
```

With no `harness-compare` on PATH, or with `TP_ANSIBLE_REPO` not set, the
recipe says so in one line and starts nothing. The runner then looks for
everything else the cases need and says each thing that is missing before
any machine is up. A run's files land under `target/harness/`, gitignored.

**A case** is one role of the Ansible source: `systemd_time`, `root_user`,
`hashicorp_packer` and `cuda`, each on Ubuntu 24.04. It gets two machines,
one at a time, each with 1 GiB of memory. On the first, `ansible-playbook`
runs the original role twice, from an export of the commit the case file
names (the one in `conversion/SOURCE`), through a playbook the runner writes
from the case's list of roles. On the second, `build/tp-roles-base` runs the
companion's test playbook of the same name twice, with the case's vars file
(`crates/tp-roles-base-test/vars/<role>.toml`). What each machine then holds
is captured as sections of lines (`packages`, `timezone`, `sshd`, `sudoers`,
`apt sources`, `groups` and more), and the two captures are compared. The
case prints the answer and then `PASS <case>` or `FAIL <case>: <why>`. A
case that fails does not stop the next.

**Pre-seeds.** A case may have a pre-seed, `scripts/oracle-preseed/<case>.sh`,
run as root on both machines before anything else: `cuda` installs
`docker.io` (the Ansible handler restarts docker), `hashicorp_packer`
installs `vm_server`'s packages (the Ansible `vm_server` is not run; its
port is a rewrite, so the pre-seed stands in for its groups). `cuda`
overrides the package lists to a small one on both sides (no driver, so no
reboot; one package from the archive): extra vars for Ansible, the vars file
for telepatch.

**Written-down differences.** Where telepatch deliberately differs from
Ansible, the file the case names as its `differences`,
`tests/oracle/intended/<case>.json`, says so; a case with no file must match
exactly. The file is a JSON list of entries. An entry has a `why`, the
reason for the difference, and the lines of the capture it covers: `adds`
for a line telepatch has and Ansible does not, `lacks` for a line telepatch
lacks, each as `{"section": "sudoers", "line": "<the line>"}`. An entry may
be limited to some distros with `distros` (see
`tests/oracle/intended/README`). The lines are applied to Ansible's capture
before the two are compared, so an `adds` line telepatch lacks still fails,
as does a `lacks` line Ansible never had, a section the capture does not
have, or a difference nobody wrote down. Cases here: `root_user.json`,
`hashicorp_packer.json` and `cuda.json`; `systemd_time` matches exactly.

## License

MIT. See [LICENSE](LICENSE).
