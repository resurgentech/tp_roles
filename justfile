# Settings (TP_MACHINES, the machine provider of the VM runners) come from .env
# (gitignored; .env.example shows them).
set dotenv-load

# Lint, as telepatch's `just lint`: rustfmt and clippy with warnings denied.
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

# Build the static x86_64 musl tp-roles-base (the test companion's binary)
# into build/tp-roles-base and check it is static.
musl:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --release --target x86_64-unknown-linux-musl --bin tp-roles-base
    mkdir -p build
    cp target/x86_64-unknown-linux-musl/release/tp-roles-base build/tp-roles-base
    info=$(file -b build/tp-roles-base)
    echo "file: $info"
    case "$info" in
        *"statically linked"*|*"static-pie linked"*) echo "static: yes" ;;
        *) echo "static: NO" >&2; exit 1 ;;
    esac
    build/tp-roles-base list

# Verify conversion/ against its recorded provenance (conversion/SOURCE) and
# check any understanding doc in it. `just check-conversion`
check-conversion:
    bash scripts/check-conversion.sh

# Self-tests of the comparison logic, the VM oracle (the harness's, with this
# repo's case table and checks, scripts/site/) and check-conversion.sh. No VM,
# docker or network. The harness scripts are telepatch's
# (../telepatch/scripts/harness).
test-oracle-selftest:
    bash scripts/site/run.sh lib/compare.sh --self-test
    bash scripts/check-conversion.sh --self-test
    bash scripts/site/run.sh test-vm-oracle.sh --self-test

# The ansible commit the ports were made from (conversion/SOURCE at port
# time). The oracle compares against it, not ansible master.
ported_ansible := "79d1ca16bfdeb678496986e1d7a0d407b06f4b45"

# On demand: Ansible against telepatch on a VM. Two fresh VMs from
# ubuntu2404.qcow2, one at a time (the original role with ansible-playbook from
# this machine on one, build/tp-roles-base over SSH on the other; `just musl`
# first), their image-state captures diffed. Outputs in
# build/test-vm-oracle/<case>-<distro>/. Cases: systemd_time, root_user,
# hashicorp_packer, cuda (scripts/site/oracle.cases); intended differences in
# tests/oracle/intended/<case>.txt. `just test-vm-oracle ubuntu2404 systemd_time`
test-vm-oracle distro case:
    ANSIBLE_SHA=${ANSIBLE_SHA:-{{ported_ansible}}} bash scripts/site/run.sh test-vm-oracle.sh {{distro}} {{case}}
