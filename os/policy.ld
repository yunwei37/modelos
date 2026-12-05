SECTIONS { /DISCARD/ : { *(.eh_frame*) *(.gcc_except_table*) *(.data.DW.ref.*) } }
INSERT BEFORE .text;
