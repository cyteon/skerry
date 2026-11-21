use limine::request::ModulesRequest;

use crate::fs::FS;

#[unsafe(link_section = ".requests")]
pub static MODULES: ModulesRequest = ModulesRequest::new();

pub fn unpack() {
    let initrd = MODULES
        .response()
        .expect("no modules")
        .modules()
        .iter()
        .find(|m| m.path() == "/boot/initrd.tar")
        .expect("no initrd module")
        .data();

    let mut fs = FS.lock();

    let mut offset = 0;
    loop {
        if offset + 512 > initrd.len() {
            break;
        }

        let header = &initrd[offset..offset + 512];
        if header[0] == 0 {
            break;
        }

        let size = parse_octal(&header[124..136]);

        let name_bytes = &header[0..100];
        let name_end = name_bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(name_bytes.len());
        let name =
            core::str::from_utf8(&name_bytes[..name_end]).expect("invalid utf8 in file name");

        let typeflag = header[156];
        if typeflag == b'0' || typeflag == b'\0' {
            let file_data = &initrd[offset + 512..offset + 512 + size];
            let (dir, file_name) = name.rsplit_once('/').unwrap_or(("", name));

            let parent = fs.create_path(dir).unwrap();
            fs.create_file(parent, file_name, file_data.to_vec())
                .unwrap();
        } else if typeflag == b'5' {
            fs.create_path(name).unwrap();
        }

        crate::debug!("unpacking {} ({} bytes)", name, size);

        offset = offset + 512 + size.div_ceil(512) * 512;
    }
}

fn parse_octal(field: &[u8]) -> usize {
    let mut value = 0;

    for &byte in field {
        match byte {
            b'0'..=b'7' => {
                value = value * 8 + (byte - b'0') as usize;
            }
            _ => break,
        }
    }

    value
}
