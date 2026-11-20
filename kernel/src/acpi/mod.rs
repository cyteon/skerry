use core::str::from_utf8;

use alloc::vec::Vec;
use x86_64::PhysAddr;

use crate::{
    acpi::madt::{Polarity, TriggerMode},
    memory::phys_to_virt,
};

mod hpet;
pub mod madt;
mod rsdp;
mod sdt;

pub struct AcipInfo {
    pub local_apic_addr: PhysAddr,
    pub cpus: Vec<madt::Cpu>,
    pub ioapics: Vec<madt::IoApic>,
    pub interrupt_overrides: Vec<madt::InterruptOverride>,
    pub legacy_pics_installed: bool,
    pub hpet: Option<hpet::Hpet>,
}

static ACPI_INFO: spin::Once<AcipInfo> = spin::Once::new();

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

    let hpet = if let Some(addr) = hpet_addr {
        hpet::parse(addr)
    } else {
        crate::warn!("no hpet found");
        None
    };

    ACPI_INFO.call_once(|| AcipInfo {
        local_apic_addr: PhysAddr::new(madt.local_apic_addr as u64),
        cpus: madt.cpus,
        ioapics: madt.ioapics,
        interrupt_overrides: madt.interrupt_overrides,
        legacy_pics_installed: madt.legacy_pics_installed,
        hpet,
    });

    crate::info!("acpi info initialized");
}

pub fn info() -> &'static AcipInfo {
    ACPI_INFO.get().expect("acpi info not initialized")
}

pub fn irq_to_gsi(irq: u8) -> (u32, Polarity, TriggerMode) {
    let acpi = info();

    for override_ in &acpi.interrupt_overrides {
        if override_.irq_source == irq {
            let polarity = match &override_.polarity {
                Polarity::BusDefault => Polarity::ActiveHigh,
                p => p.clone(),
            };

            let trigger = match &override_.trigger {
                TriggerMode::BusDefault => TriggerMode::Edge,
                t => t.clone(),
            };

            return (override_.gsi, polarity, trigger);
        }
    }

    (
        irq as u32,
        madt::Polarity::ActiveHigh,
        madt::TriggerMode::Edge,
    )
}
