use crate::arch::io::outb;

const PIC1_DATA: u16 = 0x21;
const PIC2_DATA: u16 = 0xA1;

pub fn disable() {
    outb(PIC1_DATA, 0xFF);
    outb(PIC2_DATA, 0xFF);

    crate::info!("pic disabled");
}
