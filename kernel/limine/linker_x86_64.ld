OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)

ENTRY(_start)

PHDRS {
    text            PT_LOAD FLAGS(0x05);
    rodata          PT_LOAD FLAGS(0x04);
    data            PT_LOAD FLAGS(0x06);
}

SECTIONS
{
    . = 0xffffffff80000000;

    __text_start = .;
    .text : { *(.text .text.*) } :text
    __text_end = .;

    . = ALIGN(4096);

    __rodata_start = .;
    .rodata : { *(.rodata .rodata.*) } :rodata
    __rodata_end = .;

    . = ALIGN(4096);

    __data_start = .;
    .data : {
        *(.data .data.*)
        KEEP(*(.requests))
    } :data
    .bss : {
        *(.bss .bss.*)
        *(COMMON)
    } :data
    __data_end = .;

    /DISCARD/ : { *(.eh_frame*) *(.note .note.*) *(.comment) }
}
