bits 64
org 0x400000

start:
    mov rdi, 1 ; stdout
    lea rsi, [rel msg]
    mov rdx, msg_len
    mov rax, 1 ; WRITE
    int 0x80

    xor rdi, rdi
    xor rax, rax
    int 0x80

msg: db "hello from userspace", 10
msg_len: equ $ - msg
