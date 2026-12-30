# Settings come from .env (gitignored; .env.example shows them):
# TP_ANSIBLE_REPO, the checkout of the Ansible source that the comparisons read.
set dotenv-load

# Lint, as telepatch's `just lint`: rustfmt and clippy with warnings denied.
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

# build/tp-roles-base, the static binary of the test companion, which the
# comparisons run: `tp build` makes it and prints its path, and this copies that
# file there, mode 755. It needs `tp`, telepatch's command, on PATH; with
# none it says how to get one and builds nothing.
[no-exit-message]
musl:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! command -v tp >/dev/null 2>&1; then
        echo "just musl: no tp on PATH. tp is telepatch's command: cargo install --locked --path ../telepatch/crates/tp" >&2
        exit 1
    fi
    bin=$(tp build)
    mkdir -p build
    install -m 755 "$bin" build/tp-roles-base

# Verify conversion/ against its recorded provenance (conversion/SOURCE) and
# check any understanding doc in it. `just check-conversion`
check-conversion:
    bash scripts/check-conversion.sh

# No machine, docker or network. The comparison cases are held by `cargo test`
# (crates/tp-roles-base-test/tests/oracle_cases.rs), so what is left here is
# the self-test of check-conversion.sh: its check of the originals, on fixtures.
test-oracle-selftest:
    bash scripts/check-conversion.sh --self-test

# On demand: Ansible against telepatch, the cases of tests/oracle/cases.json
# (systemd_time, root_user, hashicorp_packer, cuda). Each case gets two fresh
# machines from the machine provider at tests/machine-provider, one at a time:
# the original role runs on one and build/tp-roles-base (`just musl` first) on
# the other, and what the two machines hold is compared. The runner is
# harness-compare, telepatch's case-file runner, from PATH; the Ansible source
# is the checkout that TP_ANSIBLE_REPO names in .env, at the commit in the case
# file. With no harness-compare, or no TP_ANSIBLE_REPO, it says so and starts
# nothing.
# `just test-compare` runs every case, `just test-compare root_user` one.
[positional-arguments]
[no-exit-message]
test-compare *names:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! command -v harness-compare >/dev/null 2>&1; then
        echo "just test-compare: no harness-compare on PATH. It is telepatch's case-file runner, and telepatch's README says how to get it." >&2
        exit 2
    fi
    if [[ -z ${TP_ANSIBLE_REPO:-} ]]; then
        echo "just test-compare: TP_ANSIBLE_REPO is not set. Set it in .env to a checkout of the Ansible source that has the commit of tests/oracle/cases.json." >&2
        exit 2
    fi
    exec harness-compare --cases tests/oracle/cases.json --site build/tp-roles-base --ansible "$TP_ANSIBLE_REPO" "$@"
