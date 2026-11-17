use core::hint::spin_loop;

use crate::arch::io::{inb, outb};

const GATE: u16 = 0x61;
const PIT_CH2: u16 = 0x42;
const PIT_REG: u16 = 0x43;

pub fn wait_ms(ms: u64) {
    let count = 1_193_182 * ms / 1000;

    let base = inb(GATE) & !0b11;
    outb(GATE, base);
    outb(PIT_REG, 0b1011_0000);

    outb(PIT_CH2, count as u8);
    outb(PIT_CH2, (count >> 8) as u8);

    outb(GATE, base | 1);

    while inb(GATE) & 0x20 == 0 {
        spin_loop();
    }

    outb(GATE, base);
}
