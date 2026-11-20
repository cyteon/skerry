use core::sync::atomic::{AtomicU64, Ordering};

use x86_64::VirtAddr;

use crate::{
    acpi::{
        self,
        madt::{IoApic, Polarity, TriggerMode},
    },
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

    for pin in 0..count {
        write(0x10 + pin * 2, 1 << 16);
        write(0x11 + pin * 2, 0);
    }
}

pub fn route(gsi: u32, vector: u8, apic_id: u8, polarity: Polarity, trigger: TriggerMode) {
    let ioapic = IOAPIC.get().expect("i/o apic not initialized");

    let pin = gsi - ioapic.gsi_base;

    let mut low = vector as u32;

    if polarity == Polarity::ActiveLow {
        low |= 1 << 13;
    }

    if trigger == TriggerMode::Level {
        low |= 1 << 15;
    }

    let high = (apic_id as u32) << 24;

    write(0x10 + pin * 2, low);
    write(0x11 + pin * 2, high);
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
