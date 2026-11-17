use crate::{acpi, arch::pic};

pub fn init() {
    let acpi = acpi::info();

    if acpi.legacy_pics_installed {
        pic::disable();
    }
}
