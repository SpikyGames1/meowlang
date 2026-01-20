global _start
section .text
_start:
    push rbp
    mov rbp, rsp
    sub rsp, 1024
    push 0
    pop qword [rbp-8]
L0:
    push qword [rbp-8]
    push 5
    pop rbx
    pop rax
    cmp rax, rbx
    setl al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L1
    push qword [rbp-8]
    pop rax
    add rax, '0'
    mov [num_buffer], al
    mov byte [num_buffer+1], 10
    mov rax, 1
    mov rdi, 1
    mov rsi, num_buffer
    mov rdx, 2
    syscall
    push qword [rbp-8]
    push 1
    pop rbx
    pop rax
    add rax, rbx
    push rax
    pop qword [rbp-8]
    jmp L0
L1:
    push str0
    pop rsi
    mov rax, 1
    mov rdi, 1
    mov rdx, 100
    syscall
    mov rax, 60
    xor rdi, rdi
    syscall

section .data
    num_buffer times 20 db 0
    str0: db `Done!`, 10, 0
