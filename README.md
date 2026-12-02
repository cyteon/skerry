# Skerry

A hobby x86-64 kernel written in rust from scratch

## Architectures

Skerry is currently only made to target x86-64, but it has been designed to be architecture agnostic. All x86-64 specific code is contained in `kernel/src/arch/x86_64`, and is exposed via `arch::`, so a new architecture just needs to be implemented in `kernel/src/arch/<arch>` and the rest of the kernel should work (in theory).

TODO: Stop using VirtAddr and PhysAddr from the x86_64 crate everywhere.
