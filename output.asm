global _start
section .text
_start:
    push rbp
    mov rbp, rsp
    sub rsp, 2048
    push 5
    pop qword [rbp-8]
    push qword [rbp-8]
    push 5
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L0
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
    jmp L1
L0:
L1:
    push qword [rbp-8]
    push 10
    pop rbx
    pop rax
    cmp rax, rbx
    setne al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L2
    push str1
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
    jmp L3
L2:
L3:
    push 1
    pop qword [rbp-16]
    push 1
    pop qword [rbp-24]
    push qword [rbp-16]
    push 1
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    push qword [rbp-24]
    push 1
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    pop rbx
    pop rax
    test rax, rax
    setne al
    test rbx, rbx
    setne bl
    and al, bl
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L4
    push str2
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
    jmp L5
L4:
L5:
    push qword [rbp-8]
    push 5
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    push qword [rbp-8]
    push 10
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    pop rbx
    pop rax
    or rax, rbx
    test rax, rax
    setne al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L6
    push str3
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
    jmp L7
L6:
L7:
    push 0
    pop qword [rbp-32]
    push qword [rbp-32]
    pop rax
    test rax, rax
    sete al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L8
    push str4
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
    jmp L9
L8:
L9:
    push qword [rbp-8]
    push 3
    pop rbx
    pop rax
    cmp rax, rbx
    setg al
    movzx rax, al
    push rax
    push qword [rbp-8]
    push 10
    pop rbx
    pop rax
    cmp rax, rbx
    setl al
    movzx rax, al
    push rax
    pop rbx
    pop rax
    test rax, rax
    setne al
    test rbx, rbx
    setne bl
    and al, bl
    movzx rax, al
    push rax
    push qword [rbp-8]
    push 100
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    pop rbx
    pop rax
    or rax, rbx
    test rax, rax
    setne al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L10
    push str5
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
    jmp L11
L10:
L11:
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
    str0: db `Equal!`, 10, 0
    str1: db `Not equal!`, 10, 0
    str2: db `Both true!`, 10, 0
    str3: db `x is 5 or 10`, 10, 0
    str4: db `Flag is false!`, 10, 0
    str5: db `Complex logic works!`, 10, 0
