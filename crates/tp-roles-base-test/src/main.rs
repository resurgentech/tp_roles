use std::process::ExitCode;

fn main() -> ExitCode {
    telepatch::cli::main(&tp_roles_base_test::playbooks()).run()
}
