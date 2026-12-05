fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:include=-T{dir}/include");
    println!("cargo:rerun-if-changed=include");
}
