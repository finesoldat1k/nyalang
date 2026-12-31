use std::path::{Path, PathBuf};

fn main() {
    let mut build = cc::Build::new();
    build.cpp(true);
    build.file(PathBuf::from("./native/lld_bridge.cpp"));
    build.compile("lld_bridge");
    println!("cargo::rerun-if-changed=native/lld_bridge.cpp")
}

fn llvm_config(config: &Path, args: &[&str]) -> Result<String, String> {
    
}