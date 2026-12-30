fn main() {
    let out = std::process::Command::new("rustc")
        .arg("-V")
        .output()
        .expect("rustc");
    println!(
        "cargo:rustc-env=COMPILER={}",
        String::from_utf8_lossy(&out.stdout).trim()
    );
    println!("cargo:rerun-if-changed=build.rs");
}
