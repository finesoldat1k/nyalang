use std::path::{Path, absolute};
use std::process::Command;

pub fn link(object_path: &Path, output_path: &Path) -> Result<(), String> {
    let cc = Command::new("cc")
        .arg(absolute(object_path).map_err(|error| format!("failed to get absolute path from object_path: {}", error))?)
        .arg("-o")
        .arg(absolute(output_path).map_err(|error| format!("failed to get absolute path from output_path: {}", error))?)
        .status().map_err(|error| error.to_string())?;
    if !cc.success() {
        return Err("error while running cc".to_string())
    }

    Ok(())
}
