ENTRY(_start)

SECTIONS
{
    . = 0xffffffff80000000;

    .text : ALIGN(4K)
    {
        *(.text .text.*)
    }

    .rodata : ALIGN(4K)
    {
        *(.rodata .rodata.*)
    }

    .requests_start : ALIGN(8)
    {
        KEEP(*(.requests_start))
    }

    .requests : ALIGN(8)
    {
        KEEP(*(.requests))
    }

    .requests_end : ALIGN(8)
    {
        KEEP(*(.requests_end))
    }

    .data : ALIGN(4K)
    {
        *(.data .data.*)
    }

    .bss : ALIGN(4K)
    {
        *(COMMON)
        *(.bss .bss.*)
    }

    /DISCARD/ :
    {
        *(.eh_frame .eh_frame_hdr)
        *(.comment)
    }
}
