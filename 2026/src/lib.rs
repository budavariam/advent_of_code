//! Shared helpers for the 2026 solutions.

use std::fs;
use std::path::Path;

/// Reads `input.txt` from the given crate directory (pass `env!("CARGO_MANIFEST_DIR")`).
pub fn read_input(crate_dir: &str) -> String {
    let path = Path::new(crate_dir).join("input.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()))
}
