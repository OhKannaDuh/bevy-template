use std::path::Path;

const CONFIG_FILE: &str = "../config-wasm32.toml";

pub fn build() {
    println!("cargo::rerun-if-changed={}", CONFIG_FILE);

    if Path::new(CONFIG_FILE).exists() {
        println!("cargo::rustc-cfg=has_bundled_config");
    }
}
