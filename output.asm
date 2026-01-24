global _start
section .text
_start:
    push rbp
    mov rbp, rsp
    sub rsp, 2048
    push 1
    pop qword [rbp-8]
    push 100
    pop qword [rbp-16]
L0:
    push qword [rbp-8]
    push qword [rbp-16]
    pop rbx
    pop rax
    cmp rax, rbx
    setle al
    movzx rax, al
    test rax, rax
    jz L1
    push qword [rbp-8]
    pop rax
    call print_number
    push qword [rbp-8]
    push 1
    pop rbx
    pop rax
    add rax, rbx
    mov qword [rbp-8], rax
    jmp L0
L1:
    push str0
    pop rsi
    mov rdi, rsi
    xor rcx, rcx
.strlen_loop:
    cmp byte [rdi], 0
    je .strlen_done
    inc rdi
    inc rcx
    jmp .strlen_loop
.strlen_done:
    mov rdx, rcx
    mov rax, 1
    mov rdi, 1
    syscall
    mov rax, 60
    xor rdi, rdi
    syscall

print_number:
    push rax
    push rbx
    push rcx
    push rdx
    mov rbx, rax
    test rbx, rbx
    jnz .not_zero
    mov byte [num_buffer], '0'
    mov byte [num_buffer+1], 10
    mov rax, 1
    mov rdi, 1
    mov rsi, num_buffer
    mov rdx, 2
    syscall
    jmp .done
.not_zero:
    mov rcx, num_buffer
    add rcx, 19
    mov byte [rcx], 10
    dec rcx
    mov rax, rbx
.extract:
    mov rdx, 0
    mov rbx, 10
    div rbx
    add dl, 48
    mov [rcx], dl
    dec rcx
    cmp rax, 0
    jne .extract
    inc rcx
    mov rax, 1
    mov rdi, 1
    mov rsi, rcx
    mov rdx, num_buffer
    add rdx, 20
    sub rdx, rcx
    syscall
.done:
    pop rdx
    pop rcx
    pop rbx
    pop rax
    ret

section .data
    num_buffer times 20 db 0
    str0: db `Done!`, 10, 0
