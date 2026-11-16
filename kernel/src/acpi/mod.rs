use core::str::from_utf8;

use crate::memory::phys_to_virt;

mod madt;
mod rsdp;
mod sdt;

pub fn init() {
    let table = rsdp::locate();

    for table in sdt::tables(&table) {
        let ptr = phys_to_virt(table).as_ptr::<u8>();
        let signature = unsafe { ptr.cast::<[u8; 4]>().read() };
        crate::debug!(
            "acpi table {} at {:?}",
            from_utf8(&signature).expect("invalid acpi table signature"),
            table
        );
    }

    let madt_addr = sdt::find(&table, b"APIC").expect("no madt");
    let madt = madt::parse(madt_addr);

    let hpet_addr = sdt::find(&table, b"HPET");

    if let Some(addr) = hpet_addr {
        // todo: hpet stuff
    } else {
        crate::warn!("no hpet found");
    }
}
