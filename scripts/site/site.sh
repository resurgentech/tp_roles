# shellcheck shell=bash
# tp_roles' config for the shared test harness (../telepatch/scripts/harness,
# T180). Sourced, never run: by run.sh (the one way the justfile calls a
# harness script) and by the scripts here that source harness libs. Every
# value can be overridden by an environment variable of the same name. This is
# where the site's binary is named; the harness holds none. The machine
# provider is not set here: TP_MACHINES comes from the caller's environment or
# this repo's .env (see .env.example).
# The binary is the test companion's (`just musl` builds it into
# build/tp-roles-base); the oracle's Ansible commit is conversion/SOURCE.
_tp_site=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
export TP_SITE_DIR=${TP_SITE_DIR:-$_tp_site}
export TP_HARNESS=${TP_HARNESS:-$TP_SITE_DIR/../telepatch/scripts/harness}
export TP_SITE_BIN=${TP_SITE_BIN:-build/tp-roles-base}
export TP_ORACLE_CASES=${TP_ORACLE_CASES:-$TP_SITE_DIR/scripts/site/oracle.cases}
export TP_ORACLE_CHECKS=${TP_ORACLE_CHECKS:-$TP_SITE_DIR/scripts/site/oracle-checks.sh}
export TP_INTENDED_DIR=${TP_INTENDED_DIR:-$TP_SITE_DIR/tests/oracle/intended}
export TP_ORACLE_SOURCE=${TP_ORACLE_SOURCE:-$TP_SITE_DIR/conversion/SOURCE}
export TP_ANSIBLE_REPO=${TP_ANSIBLE_REPO:-$TP_SITE_DIR/../ansible}
unset _tp_site
