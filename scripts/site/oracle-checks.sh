# shellcheck shell=bash
# tp_roles' checks for the harness's test-vm-oracle.sh (read through
# TP_ORACLE_CHECKS; scripts/site/site.sh sets it). The case table is
# scripts/site/oracle.cases; the runner, the comparison and the image-state
# self-test live in the harness. What is here: the expectations of this site's
# cases, their wrapper playbooks and their pre-seed scripts.
#
# One case per role of ansible_labtwo_2's labtwo.yml that the library holds
# (systemd_time, root_user, hashicorp_packer, cuda), the case name lowercase
# because a machine name allows only lowercase letters, digits and -. The run name is the test
# companion's playbook of the same name (crates/tp-roles-base-test); its binary
# is build/tp-roles-base (`just musl`). The vars files are the companion's
# (crates/tp-roles-base-test/vars/<role>.toml: cuda's small lists,
# hashicorp_packer's login user, the others the role's defaults). Pre-seed
# scripts (scripts/oracle-preseed/<case>.sh) run as root on both VMs before the
# pre-state capture: cuda docker.io, hashicorp_packer vm_server's packages (for
# its groups). src_repos has a pre-seed but is not a case yet (T158).

selftest_roles() {
    local t=$1 fails=0 got c role want side
    local v=crates/tp-roles-base-test/vars
    # case -> "playbook|tp|vars|roles|preseed" (extra is checked below)
    local -A expect=(
        [systemd_time]="playbooks/tp_labtwo_systemd_time.yml|systemd_time|$v/systemd_time.toml|systemd_time|"
        [root_user]="playbooks/tp_labtwo_root_user.yml|root_user|$v/root_user.toml|root_user|"
        [hashicorp_packer]="playbooks/tp_labtwo_hashicorp_packer.yml|hashicorp_packer|$v/hashicorp_packer.toml|hashicorp_packer|scripts/oracle-preseed/hashicorp_packer.sh"
        [cuda]="playbooks/tp_labtwo_cuda.yml|cuda|$v/cuda.toml|cuda|scripts/oracle-preseed/cuda.sh"
    )
    for c in "${!expect[@]}"; do
        got=$(oracle_config "$c" && echo "$OC_PLAYBOOK|$OC_TP|$OC_VARS|$OC_ROLES|$OC_PRESEED")
        if [[ $got == "${expect[$c]}" ]]; then echo "ok   oracle_config $c"; else echo "FAIL oracle_config $c -> '$got'"; fails=1; fi
        # the machine names of both sides pass the harness's name check (lowercase, no `_`)
        for side in ansible telepatch; do
            got=$(machine_name_for "$c" "$side" 20261114t051210z)
            machine_name_ok "$got" || { echo "FAIL machine name '$got' refused by machine_name_ok"; fails=1; }
        done
    done
    got=$(oracle_config systemd_time && echo "$OC_EXTRA")
    [[ $got == '{"iana_tz":"America/Los_Angeles"}' ]] || { echo "FAIL systemd_time extra: $got"; fails=1; }
    got=$(oracle_config hashicorp_packer && echo "$OC_EXTRA")
    [[ $got == '{"admin_users":["bot"]}' ]] || { echo "FAIL hashicorp_packer extra: $got"; fails=1; }
    # both sides get the same admin_users (the extra vars' and the vars file's)
    got=$(sed -n 's/^admin_users *= *//p' "$ROOT/$v/hashicorp_packer.toml")
    [[ $got == '["bot"]' ]] || { echo "FAIL hashicorp_packer vars file admin_users: $got"; fails=1; }
    got=$(oracle_config cuda && echo "$OC_EXTRA")
    [[ $got == *'"nvidia_driver_packages":[]'* && $got == *'"cuda_packages":["nvtop"]'* ]] || { echo "FAIL cuda extra (small lists): $got"; fails=1; }
    # the vars file of the tp side carries the same small lists
    grep -qx 'nvidia_driver_packages = \[\]' "$ROOT/$v/cuda.toml" && grep -qx 'cuda_packages = \["nvtop"\]' "$ROOT/$v/cuda.toml" \
        || { echo "FAIL cuda vars file lacks the small lists"; fails=1; }
    # the cases that stay in tp_basic are not here, nor roles without a case yet
    for c in labtwo_cuda dev_base dev_desktop_kept maasfix h11ssl_reboot_fix src_repos zsh; do
        if (oracle_config "$c") >/dev/null 2>&1; then echo "FAIL oracle_config accepted $c"; fails=1; fi
    done
    echo "ok   oracle_config refuses the old labtwo_ names, tp_basic's cases and unknown cases"

    # wrapper playbooks: hosts all, remote_user root, the role, the play named as in the original
    mkdir -p "$t/wrap"
    for c in "${!expect[@]}"; do
        oracle_config "$c"
        write_role_playbook "$t/wrap/$c.yml" "$OC_PLAYNAME" $OC_ROLES
        want=$(printf '%s\n' '---' "$WRAP_COMMENT" \
            "- name: labtwo, ${OC_ROLES##* }" '  hosts: all' '  remote_user: root' '  roles:'
            for role in $OC_ROLES; do echo "    - $role"; done)
        if [[ $(cat "$t/wrap/$c.yml") == "$want" ]]; then echo "ok   wrapper playbook $c"
        else echo "FAIL wrapper playbook $c:"; sed 's/^/     | /' "$t/wrap/$c.yml"; fails=1; fi
    done
    # vm_server is a rewrite with no Ansible equivalent: the pre-seed stands in
    if [[ $(grep -n '^    - ' "$t/wrap/hashicorp_packer.yml" | tr '\n' ' ') == '7:    - hashicorp_packer ' ]]
    then echo "ok   hashicorp_packer wrapper: the role alone"; else echo "FAIL hashicorp_packer wrapper roles"; fails=1; fi

    # the pre-seed scripts, on a fake root with a stub apt-get on PATH
    local r=$t/seed-root bin=$t/seed-bin
    mkdir -p "$r/etc/apt/sources.list.d" "$bin"
    printf '%s\n' '#!/bin/sh' 'echo "apt-get $*" >>"$APT_LOG"' >"$bin/apt-get"; chmod +x "$bin/apt-get"
    for c in cuda src_repos hashicorp_packer; do
        sh -n "$ROOT/scripts/oracle-preseed/$c.sh" || { echo "FAIL $c pre-seed does not parse"; fails=1; }
    done
    : >"$t/apt.log"
    PATH=$bin:$PATH APT_LOG=$t/apt.log PRESEED_ROOT=$r sh "$ROOT/scripts/oracle-preseed/cuda.sh" >/dev/null
    if grep -qE '^apt-get .*install .*docker\.io' "$t/apt.log"; then echo "ok   cuda pre-seed installs docker.io"
    else echo "FAIL cuda pre-seed: apt-get calls: $(cat "$t/apt.log")"; fails=1; fi
    : >"$t/apt.log"
    PATH=$bin:$PATH APT_LOG=$t/apt.log PRESEED_ROOT=$r sh "$ROOT/scripts/oracle-preseed/hashicorp_packer.sh" >/dev/null
    if grep -qE '^apt-get .*install .*libvirt-daemon-system' "$t/apt.log"; then echo "ok   hashicorp_packer pre-seed installs vm_server's packages"
    else echo "FAIL hashicorp_packer pre-seed: apt-get calls: $(cat "$t/apt.log")"; fails=1; fi
    PRESEED_ROOT=$r sh "$ROOT/scripts/oracle-preseed/src_repos.sh" >/dev/null
    if grep -q '^Types: deb-src' "$r/etc/apt/sources.list.d/ubuntu-src.sources"
    then echo "ok   src_repos pre-seed: ubuntu-src.sources (not yet a case; T158)"; else echo "FAIL src_repos pre-seed"; fails=1; fi
    return $fails
}

# site_self_test : the expectations of this site's cases.
site_self_test() {
    local t fails=0
    t=$(mktemp -d)
    trap 'rm -rf "$t"' RETURN
    selftest_roles "$t" || fails=1
    return $fails
}
