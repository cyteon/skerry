ENTRY(_start)

PHDRS {
    text    PT_LOAD FLAGS(0x05);
    rodata  PT_LOAD FLAGS(0x04);
    data    PT_LOAD FLAGS(0x06);
}

SECTIONS {
    . = 0x400000;
    .text : { *(.text .text.*) } :text

    . = ALIGN(4096);

    .rodata : { *(.rodata .rodata.*) } :rodata

    . = ALIGN(4096);

    .data : { *(.data .data.*) } :data
    .bss : { *(.bss .bss.*) *(COMMON) } :data

    /DISCARD/ : { *(.eh_frame*) *(.note .note.*) *(.comment) }
}
