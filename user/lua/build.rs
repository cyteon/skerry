use std::fs;

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=-T{dir}/../user.ld");
    println!("cargo:rerun-if-changed=../user.ld");
    println!("cargo:rerun-if-changed=src/main.c");

    let libc = std::env::var("DEP_SKERRY_LIBC_INCLUDE").unwrap();
    println!("cargo:rerun-if-changed={libc}");

    let src = format!("{dir}/lua");
    println!("cargo:rerun-if-changed={src}");

    let skip = [
        "lua.c",
        "luac.c",
        "onelua.c",
        "ltests.c",
        "linit.c",
        "liolib.c",
        "loslib.c",
        "loadlib.c",
        // add back later:
        "lstrlib.c",
        "ltablib.c",
        "lmathlib.c",
        "lcorolib.c",
        "lutf8lib.c",
        "ldblib.c",
    ];

    let files = fs::read_dir(&src).unwrap().filter_map(|entry| {
        let path = entry.ok()?.path();
        let name = path.file_name()?.to_str()?;

        (name.ends_with("c") && !skip.contains(&name)).then_some(path)
    });

    cc::Build::new()
        .files(files)
        .include(&libc)
        .include(&src)
        .flag("-ffreestanding")
        .flag("-fno-stack-protector")
        .flag("-fno-builtin")
        .define("lua_getlocaledecpoint()", Some("'.'"))
        .compile("lua");
}
