use alloc::vec::Vec;
use x86_64::PhysAddr;

use crate::memory::phys_to_virt;

pub struct Cpu {
    pub acpi_processor_id: u8,
    pub apic_id: u8,
    pub enabled: bool,
    pub online_capable: bool,
}

pub struct IoApic {
    pub apic_id: u8,
    pub apic_addr: PhysAddr,
    pub gsi_base: u32,
}

pub struct InterruptOverride {
    pub bus_source: u8,
    pub irq_source: u8,
    pub gsi: u32,
    pub polarity: Polarity,
    pub trigger: TriggerMode,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Polarity {
    BusDefault,
    ActiveHigh,
    ActiveLow,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TriggerMode {
    BusDefault,
    Edge,
    Level,
}

pub struct MadtData {
    pub local_apic_addr: u32,
    pub legacy_pics_installed: bool,
    pub cpus: Vec<Cpu>,
    pub ioapics: Vec<IoApic>,
    pub interrupt_overrides: Vec<InterruptOverride>,
}

pub fn parse(addr: PhysAddr) -> MadtData {
    let virt = phys_to_virt(addr);
    let ptr = virt.as_ptr::<u8>();

    let signature = unsafe { ptr.cast::<[u8; 4]>().read() };
    assert_eq!(&signature, b"APIC");

    let length = unsafe { ptr.add(4).cast::<u32>().read() };

    let apic_addr = unsafe { ptr.add(36).cast::<u32>().read() };
    crate::debug!("apic address: {:#x}", apic_addr);

    let flags = unsafe { ptr.add(40).cast::<u32>().read() };
    let legacy_pics_installed = flags & 1 == 1;

    if legacy_pics_installed {
        crate::debug!("legacy PICs are installed");
    }

    let mut cpus: Vec<Cpu> = Vec::new();
    let mut ioapics: Vec<IoApic> = Vec::new();
    let mut interrupt_overrides: Vec<InterruptOverride> = Vec::new();

    let mut offset = 44;

    while offset + 2 <= length {
        let entry = unsafe { ptr.add(offset as usize) };
        let entry_type = unsafe { entry.read() };
        let entry_len = unsafe { entry.add(1).read() };

        if entry_len < 2 || offset + entry_len as u32 > length {
            crate::warn!("invalid MADT entry at offset {:#x}", offset);
            break;
        }

        // list of types here: https://wiki.osdev.org/MADT
        if entry_type == 0 {
            let acpi_processor_id = unsafe { entry.add(2).read() };
            let apic_id = unsafe { entry.add(3).read() };
            let flags = unsafe { entry.add(4).cast::<u32>().read() };

            let enabled = flags & 0 != 1;
            let online_capable = flags & 1 == 1;

            if enabled {
                crate::debug!(
                    "enabled cpu found: acpi_processor_id {}, apic_id {}",
                    acpi_processor_id,
                    apic_id,
                );
            } else if online_capable {
                crate::debug!(
                    "disabled cpu found: acpi_processor_id {}, apic_id {}",
                    acpi_processor_id,
                    apic_id,
                );
            } else {
                crate::debug!(
                    "unusable cpu found: acpi_processor_id {}, apic_id {}",
                    acpi_processor_id,
                    apic_id
                );
            }

            cpus.push(Cpu {
                acpi_processor_id,
                apic_id,
                enabled,
                online_capable,
            });
        } else if entry_type == 1 {
            let apic_id = unsafe { entry.add(2).read() };
            let apic_addr = unsafe { entry.add(4).cast::<u32>().read() };
            let gsi_base = unsafe { entry.add(8).cast::<u32>().read() };

            crate::debug!(
                "ioapic: apic_id {}, apic_addr {:#x}, gsi_base {}",
                apic_id,
                apic_addr,
                gsi_base
            );

            ioapics.push(IoApic {
                apic_id,
                apic_addr: PhysAddr::new(apic_addr as u64),
                gsi_base,
            });
        } else if entry_type == 2 {
            let bus_source = unsafe { entry.add(2).read() };
            let irq_source = unsafe { entry.add(3).read() };
            let gsi = unsafe { entry.add(4).cast::<u32>().read() };
            let flags = unsafe { entry.add(8).cast::<u16>().read() };

            let polarity = match flags & 3 {
                0 => Polarity::BusDefault,
                1 => Polarity::ActiveHigh,
                3 => Polarity::ActiveLow,
                _ => panic!("unexpected polarity"),
            };

            let trigger = match (flags >> 2) & 3 {
                0 => TriggerMode::BusDefault,
                1 => TriggerMode::Edge,
                3 => TriggerMode::Level,
                _ => panic!("unexpected trigger mode"),
            };

            crate::debug!(
                "interrupt override: bus_source {}, irq_source {}, gsi {}, polarity {:?}, trigger {:?}",
                bus_source,
                irq_source,
                gsi,
                polarity,
                trigger
            );

            interrupt_overrides.push(InterruptOverride {
                bus_source,
                irq_source,
                gsi,
                polarity,
                trigger,
            });
        }

        offset += entry_len as u32;
    }

    MadtData {
        local_apic_addr: apic_addr,
        legacy_pics_installed,
        cpus,
        ioapics,
        interrupt_overrides,
    }
}
