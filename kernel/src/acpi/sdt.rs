use alloc::vec::Vec;
use x86_64::PhysAddr;

use crate::{acpi::rsdp::RootTable, memory::phys_to_virt};

pub fn tables(root: &RootTable) -> Vec<PhysAddr> {
    match root {
        RootTable::Rsdt(addr) => {
            let ptr = phys_to_virt(PhysAddr::new(*addr as u64)).as_ptr::<u8>();
            let signature = unsafe { ptr.cast::<[u8; 4]>().read() };
            assert_eq!(&signature, b"RSDT");

            let length = unsafe { ptr.cast::<u8>().add(4).cast::<u32>().read_unaligned() };
            let entry_count = (length - 36) / 4;

            let mut entries = Vec::new();
            for i in 0..entry_count {
                let entry_ptr =
                    unsafe { ptr.cast::<u8>().add(36 + (i * 4) as usize).cast::<u32>() };
                let entry_addr = unsafe { entry_ptr.read_unaligned() } as u64;
                entries.push(PhysAddr::new(entry_addr));
            }

            entries
        }

        RootTable::Xsdt(addr) => {
            let ptr = phys_to_virt(PhysAddr::new(*addr)).as_ptr::<u8>();
            let signature = unsafe { ptr.cast::<[u8; 4]>().read() };
            assert_eq!(&signature, b"XSDT");

            let length = unsafe { ptr.cast::<u8>().add(4).cast::<u32>().read_unaligned() };
            let entry_count = (length - 36) / 8;

            let mut entries = Vec::new();
            for i in 0..entry_count {
                let entry_ptr =
                    unsafe { ptr.cast::<u8>().add(36 + (i * 8) as usize).cast::<u64>() };
                let entry_addr = unsafe { entry_ptr.read_unaligned() };
                entries.push(PhysAddr::new(entry_addr));
            }

            entries
        }
    }
}

pub fn find(root: &RootTable, signature: &[u8; 4]) -> Option<PhysAddr> {
    let tables = tables(root);

    for table in tables {
        let ptr = phys_to_virt(table).as_ptr::<u8>();
        let table_signature = unsafe { ptr.cast::<[u8; 4]>().read() };

        if &table_signature == signature {
            return Some(table);
        }
    }

    None
}
