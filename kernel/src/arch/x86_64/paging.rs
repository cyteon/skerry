use x86_64::{PhysAddr, VirtAddr, registers::control::Cr3};

use crate::memory::phys_to_virt;

const PRESENT: u64 = 1 << 0;
const WRITABLE: u64 = 1 << 1;
const USER_ACCESSIBLE: u64 = 1 << 2;
const HUGE: u64 = 1 << 7;
const NO_EXECUTE: u64 = 1 << 63;

const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

fn index(virt: VirtAddr, level: u8) -> usize {
    let shift = 12 + 9 * (level as u64 - 1);
    ((virt.as_u64() >> shift) & 0x1FF) as usize
}

fn read_entry(table: PhysAddr, index: usize) -> u64 {
    let ptr = phys_to_virt(table).as_ptr::<u64>();
    unsafe { ptr.add(index).read() }
}

pub fn translate(virt: VirtAddr) -> Option<PhysAddr> {
    let (root, _) = Cr3::read();
    let mut table = root.start_address();

    for level in (1..=4).rev() {
        let entry = read_entry(table, index(virt, level));

        if entry & PRESENT == 0 {
            return None;
        }

        let addr = entry & ADDR_MASK;
        let shift = 12 + 9 * (level as u64 - 1);

        let is_leaf = level == 1 || (entry & HUGE != 0 && (level == 2 || level == 3));

        if is_leaf {
            let mask = (1 << shift) - 1;
            let offset = virt.as_u64() & mask;
            return Some(PhysAddr::new((addr & !mask) | offset));
        }

        table = PhysAddr::new(addr);
    }

    None
}
