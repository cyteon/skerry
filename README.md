# Skerry

A hobby x86-64 kernel written in rust from scratch

<img width="1279" height="793" alt="image" src="https://github.com/user-attachments/assets/453e38e5-0dba-43ea-a065-c6433fa7653c" />

## Architectures

Skerry is currently only made to target x86-64, but it has been designed to be architecture agnostic. All x86-64 specific code is contained in `kernel/src/arch/x86_64`, and is exposed via `arch::`, so a new architecture just needs to be implemented in `kernel/src/arch/<arch>` and the rest of the kernel should work (in theory).

TODO: Stop using VirtAddr and PhysAddr from the x86_64 crate everywhere.

## Features

- Boots on both UEFI and BIOS using limine
- Working kernel with paging, interrupts and a scheduler
- Runs programs in userspace, with syscalls and a userspace heap per-process
- Has a filesystem in memory, with commands like ls, cat and mkdir
- Runs lua (core + base only) and doom

## Limitations

Skerry currently only supports keyboard input via PS/2, so it will not properly work on physical hardware without a PS/2 keyboard. In addition doom is currently hardcoded for 1280x800, so displays smaller than that wont properly work, if using a vm please use the resolution 1280x800.

## Building from source (linux or macos)

This has only been tested on linux as macos, windows is not officially supported for compiling skerry.

1. Install xorriso, qemu-system-x86_64, clang and llvm-ar

2. Install rust nightly and the x86_64-unknown-none target

```bash
rustup default nightly
rustup target add x86_64-unknown-none
```

3. Clone the repo (with submodules)

```bash
git clone --recurse-submodules https://github.com/cyteon/skerry.git
```

4. Run skerry in qemu

```bash
cd kernel
cargo run
```

5. If you want the iso, you can find it in `kernel/target/skerry.iso` after running `cargo run`

## Todo

- FXSAVE/FXRSTOR
- Add freeing memory to allocator
- A file editor
- Finish lua support
