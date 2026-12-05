#![no_std]
#![no_main]

use libskerry::*;
use skerry_abi::*;

#[unsafe(no_mangle)]
fn main() {
    let path = libskerry::args();
    let err = io::mkdir(&path);

    let parent = path
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("/");

    match err {
        0 => {}
        skerry_abi::ERR_INVALID => println!("mkdir: invalid path: {}", path),
        skerry_abi::ERR_EXISTS => println!("mkdir: path already exists: {}", path),
        skerry_abi::ERR_NOT_FOUND => println!("mkdir: path not found: {}", parent),
        skerry_abi::ERR_NOT_DIR => println!("mkdir: parent is not a directory: {}", parent),
        _ => println!("mkdir: unexpected error: {}", err),
    }
}
