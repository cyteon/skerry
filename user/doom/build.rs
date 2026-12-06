use std::fs;

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=-T{dir}/../user.ld");

    let libc = std::env::var("DEP_SKERRY_LIBC_INCLUDE").unwrap();
    println!("cargo:rerun-if-changed={libc}");

    println!("cargo:rerun-if-changed=../user.ld");
    println!("cargo:rerun-if-changed=doomgeneric");

    let src = format!("{dir}/doomgeneric/doomgeneric");

    let skip = |name: &str| {
        name.starts_with("doomgeneric_") || name.contains("sdl") || name.contains("allegro")
    };

    let files = fs::read_dir(&src).unwrap().filter_map(|entry| {
        let path = entry.ok()?.path();
        let name = path.file_name()?.to_str()?;

        (name.ends_with("c") && !skip(name)).then_some(path)
    });

    cc::Build::new()
        .files(files)
        .include(&src)
        .include(&libc)
        .flag("-ffreestanding")
        .flag("-fno-stack-protector")
        .flag("-fno-builtin")
        .define("DOOMGENERIC_RESX", "1280")
        .define("DOOMGENERIC_RESY", "800")
        .warnings(false)
        .compile("doom");
}
