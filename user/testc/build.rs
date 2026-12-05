fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=-T{dir}/../user.ld");
    println!("cargo:rerun-if-changed=../user.ld");
    println!("cargo:rerun-if-changed=src/main.c");

    cc::Build::new()
        .file("src/main.c")
        .flag("-Dmain=c_main")
        .compile("mainc");
}
