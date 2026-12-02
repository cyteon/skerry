use spin::Mutex;

static LINE: Mutex<([u8; 128], usize)> = Mutex::new(([0; 128], 0));

pub fn input(char: char) -> bool {
    let (buf, len) = &mut *LINE.lock();

    if char == '\x08' {
        if *len > 0 {
            *len -= 1;
            crate::print!("\x08 \x08");
        }

        return false;
    }

    if *len < buf.len() {
        buf[*len] = char as u8;
        *len += 1;

        crate::print!("{}", char);
    }

    char == '\n'
}

pub fn get_line(dest: &mut [u8]) -> usize {
    let (buf, len) = &mut *LINE.lock();
    let n = (*len).min(dest.len());
    dest[..n].copy_from_slice(&buf[..n]);
    *len = 0;

    n
}
