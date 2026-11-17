use x86_64::PhysAddr;

use crate::memory::phys_to_virt;

pub struct Hpet {
    pub addr: PhysAddr,
    pub number: u8,
    pub min_tick: u16,
}

pub fn parse(addr: PhysAddr) -> Option<Hpet> {
    let virt = phys_to_virt(addr);
    let ptr = virt.as_ptr::<u8>();

    let address = unsafe { ptr.add(44).cast::<u64>().read() };

    if address == 0 {
        return None;
    }

    let hpet_number = unsafe { ptr.add(52).read() };
    let minimum_tick = unsafe { ptr.add(53).cast::<u16>().read() };

    crate::debug!(
        "hpet {} at {:#x}, minimum tick {}",
        hpet_number,
        address,
        minimum_tick
    );

    Some(Hpet {
        addr: PhysAddr::new(address),
        number: hpet_number,
        min_tick: minimum_tick,
    })
}
