#!/bin/sh
set -e

KERNEL="$1"
ISO_ROOT=target/iso_root
ISO=target/skerry.iso

if [ ! -d target/limine ]; then
    git clone https://github.com/limine-bootloader/limine.git --branch=v11.x-binary --depth=1 target/limine
    make -C target/limine
fi

rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/limine" "$ISO_ROOT/EFI/BOOT"

rm -rf target/initrd
mkdir -p target/initrd/bin

for program in shell echo; do
    cp "$(dirname "$KERNEL")/$program" "$ISO_ROOT/boot/$program"
done

for program in shell echo; do
    cp "$(dirname "$KERNEL")/$program" "target/initrd/bin/$program"
done

tar --format=ustar -cf "$ISO_ROOT/boot/initrd.tar" -C target/initrd .

cp "$KERNEL" "$ISO_ROOT/boot/kernel"
cp limine/limine.conf "$ISO_ROOT/boot/limine/"

cp target/limine/limine-bios.sys "$ISO_ROOT/boot/limine/"
cp target/limine/limine-bios-cd.bin "$ISO_ROOT/boot/limine/"
cp target/limine/limine-uefi-cd.bin "$ISO_ROOT/boot/limine/"
cp target/limine/BOOTX64.EFI "$ISO_ROOT/EFI/BOOT/"

xorriso -as mkisofs -R -r -J \
    -b boot/limine/limine-bios-cd.bin \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --efi-boot boot/limine/limine-uefi-cd.bin \
    "$ISO_ROOT" -o "$ISO"

if [ "$2" = "--uefi" ]; then
    qemu-system-x86_64 -cdrom "$ISO" -m 512M -no-shutdown -no-reboot -serial stdio \
        -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
        -drive if=pflash,format=raw,file=./OVMF.fd
else
    qemu-system-x86_64 -cdrom "$ISO" -m 512M -no-shutdown -no-reboot -serial stdio
fi
