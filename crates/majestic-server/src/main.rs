//! Thin executable for the shared server CLI and supervisor library.
fn main() -> std::process::ExitCode {
    majestic_platform::run_main(majestic_server::main)
}
