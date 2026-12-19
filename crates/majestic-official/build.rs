//! Gives the Windows executable Majestic's icon and its stack, as majestic-client's
//! (`packaging/windows/exe.rs`).
#[path = "../../packaging/windows/exe.rs"]
mod windows_exe;

fn main() {
    windows_exe::resources("majestic-official");
}
