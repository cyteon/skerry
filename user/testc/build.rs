fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=-T{dir}/../user.ld");
    println!("cargo:rerun-if-changed=../user.ld");
    println!("cargo:rerun-if-changed=src/main.c");

    let libc = std::env::var("DEP_SKERRY_LIBC_INCLUDE").unwrap();
    println!("cargo:rerun-if-changed={libc}");

    cc::Build::new()
        .file("src/main.c")
        .include(&libc)
        .flag("-ffreestanding")
        .flag("-fno-stack-protector")
        .flag("-fno-builtin")
        .flag("-Dmain=c_main")
        .compile("testc");
}
