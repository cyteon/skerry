fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    println!("cargo:rustc-link-arg=-T{dir}/limine/linker_{arch}.ld");
    println!("cargo:rerun-if-changed=limine/linker_{arch}.ld");
}
