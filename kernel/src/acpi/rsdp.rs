use limine::request::RsdpRequest;

#[unsafe(link_section = ".requests")]
static RSDP: RsdpRequest = RsdpRequest::new();

pub enum RootTable {
    Rsdt(u32),
    Xsdt(u64),
}

pub fn locate() -> RootTable {
    let rsdp = RSDP.response().expect("no rsdp").address;
    crate::debug!("rsdp address: {:?}", rsdp);

    let signature = unsafe { rsdp.cast::<[u8; 8]>().read() };
    assert_eq!(&signature, b"RSD PTR ");

    let mut sum = 0u8;
    for i in 0..20 {
        let byte = unsafe { rsdp.cast::<u8>().add(i).read() };
        sum = sum.wrapping_add(byte);
    }

    assert_eq!(sum, 0);

    let revision = unsafe { rsdp.cast::<u8>().add(15).read() };
    crate::debug!("rsdp revision: {}", revision);

    if revision == 0 {
        let rsdt_addr = unsafe { rsdp.cast::<u8>().add(16).cast::<u32>().read_unaligned() };
        crate::debug!("rsdt address: {:#x}", rsdt_addr);

        return RootTable::Rsdt(rsdt_addr);
    } else if revision >= 2 {
        let xsdt_addr = unsafe { rsdp.cast::<u8>().add(24).cast::<u64>().read_unaligned() };
        crate::debug!("xsdt address: {:#x}", xsdt_addr);

        return RootTable::Xsdt(xsdt_addr);
    }

    panic!("unsupported rsdp revision: {}", revision);
}
