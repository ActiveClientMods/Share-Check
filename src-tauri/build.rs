//! Prepares the resources and permissions that Tauri needs at compile time.

/// Runs the build step of Tauri.
fn main() {
    tauri_build::build();
}
