use std::fs;

/// Reads `inputs/dayNN.txt` (relative to the crate root).
pub fn read_input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
}
