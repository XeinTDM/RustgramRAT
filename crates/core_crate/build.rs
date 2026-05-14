use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../config.json");

    let config_path = PathBuf::from("../../config.json");
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = PathBuf::from(out_dir).join("config.xor");

    let config_data = fs::read(config_path).unwrap_or_else(|_| b"{}".to_vec());
    let xor_key = 0x5A;
    let obfuscated_data: Vec<u8> = config_data.iter().map(|b| b ^ xor_key).collect();

    fs::write(dest_path, obfuscated_data).unwrap();
}
