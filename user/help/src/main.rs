#![no_std]
#![no_main]

use libskerry::*;

#[unsafe(no_mangle)]
fn main() {
    println!("Available commands:");
    println!("  help");
    println!("  echo {{message}}");
    println!("  ls {{path}}");
    println!("  cat {{path}}");
    println!("  doom");
    println!("  lua [file (optional)]");
}
