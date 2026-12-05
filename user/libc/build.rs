fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:include={dir}/include");
    println!("cargo:rerun-if-changed=include");

    cc::Build::new()
        .file("c/printf.c")
        .include(format!("{dir}/include"))
        .flag("-ffreestanding")
        .flag("-fno-stack-protector")
        .flag("-fno-builtin")
        .compile("cprintf");
}
