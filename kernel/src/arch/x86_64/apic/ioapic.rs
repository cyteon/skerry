use core::sync::atomic::{AtomicU64, Ordering};

use x86_64::VirtAddr;

use crate::{
    acpi::{self, madt::IoApic},
    arch::paging,
    memory::{phys_to_virt, vmm},
};

static IOAPIC: spin::Once<VirtIoApic> = spin::Once::new();

struct VirtIoApic {
    pub apic_id: u8,
    pub virt_addr: VirtAddr,
    pub gsi_base: u32,
}

pub fn init() {
    let acpi = acpi::info();

    if acpi.ioapics.is_empty() {
        panic!("no i/o apics found");
    }

    if acpi.ioapics.len() > 1 {
        crate::warn!("{} i/o apics ignored", acpi.ioapics.len() - 1);
    }

    let ioapic = acpi.ioapics.get(0).unwrap();
    let virt = phys_to_virt(ioapic.apic_addr);

    paging::map_page(
        vmm::kernel_root(),
        virt,
        ioapic.apic_addr,
        paging::WRITABLE | paging::NO_EXECUTE | paging::NO_CACHE,
    )
    .unwrap();

    IOAPIC.call_once(|| VirtIoApic {
        apic_id: ioapic.apic_id,
        virt_addr: virt,
        gsi_base: ioapic.gsi_base,
    });

    let count = ((read(0x01) >> 16) & 0xFF) + 1;
    crate::info!(
        "i/o apic at {:#x}, {} entries",
        ioapic.apic_addr.as_u64(),
        count
    );
}

fn read(reg: u32) -> u32 {
    let ioapic = IOAPIC.get().expect("i/o apic not initialized");
    let base = ioapic.virt_addr;

    unsafe {
        (base + 0x00u64).as_mut_ptr::<u32>().write_volatile(reg);
        (base + 0x10u64).as_mut_ptr::<u32>().read_volatile()
    }
}

fn write(reg: u32, value: u32) {
    let ioapic = IOAPIC.get().expect("i/o apic not initialized");
    let base = ioapic.virt_addr;

    unsafe {
        (base + 0x00u64).as_mut_ptr::<u32>().write_volatile(reg);
        (base + 0x10u64).as_mut_ptr::<u32>().write_volatile(value);
    }
}
