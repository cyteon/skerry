use spin::Mutex;

static LINE: Mutex<([u8; 128], usize)> = Mutex::new(([0; 128], 0));

pub fn input(char: char) -> bool {
    crate::print!("{}", char);

    let (buf, len) = &mut *LINE.lock();

    if *len < buf.len() {
        buf[*len] = char as u8;
        *len += 1;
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
