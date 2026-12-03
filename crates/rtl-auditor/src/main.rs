use std::process::ExitCode;

fn main() -> ExitCode {
    println!("rtl-auditor {}", rtl_auditor::VERSION);
    println!("Bootstrap build: RTL analysis pipeline is not implemented yet.");
    ExitCode::SUCCESS
}
