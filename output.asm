global _start
section .text
_start:
    push rbp
    mov rbp, rsp
    sub rsp, 2048
    push 42
    pop qword [rbp-8]
    push qword [rbp-8]
    pop rax
    call print_int
    push qword [float0]
    pop qword [rbp-16]
    push qword [rbp-16]
    movsd xmm0, [rsp]
    add rsp, 8
    call print_float
    push 1
    pop qword [rbp-24]
    push 0
    pop qword [rbp-32]
    push qword [rbp-24]
    pop rax
    call print_bool
    push qword [rbp-32]
    pop rax
    call print_bool
    push 100
    pop qword [rbp-40]
    push qword [rbp-40]
    pop rax
    call print_int
    push qword [rbp-8]
    push 30
    pop rbx
    pop rax
    cmp rax, rbx
    setg al
    movzx rax, al
    push rax
    pop qword [rbp-48]
    push qword [rbp-48]
    pop rax
    call print_bool
    push 10
    pop qword [rbp-56]
    push 3
    pop qword [rbp-64]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    add rax, rbx
    push rax
    pop qword [rbp-72]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    sub rax, rbx
    push rax
    pop qword [rbp-80]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    imul rax, rbx
    push rax
    pop qword [rbp-88]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cqo
    idiv rbx
    push rax
    pop qword [rbp-96]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cqo
    idiv rbx
    mov rax, rdx
    push rax
    pop qword [rbp-104]
    push qword [rbp-72]
    pop rax
    call print_int
    push qword [rbp-80]
    pop rax
    call print_int
    push qword [rbp-88]
    pop rax
    call print_int
    push qword [rbp-96]
    pop rax
    call print_int
    push qword [rbp-104]
    pop rax
    call print_int
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    setl al
    movzx rax, al
    push rax
    pop qword [rbp-112]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    setg al
    movzx rax, al
    push rax
    pop qword [rbp-120]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    setle al
    movzx rax, al
    push rax
    pop qword [rbp-128]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    setge al
    movzx rax, al
    push rax
    pop qword [rbp-136]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    sete al
    movzx rax, al
    push rax
    pop qword [rbp-144]
    push qword [rbp-56]
    push qword [rbp-64]
    pop rbx
    pop rax
    cmp rax, rbx
    setne al
    movzx rax, al
    push rax
    pop qword [rbp-152]
    push qword [rbp-112]
    pop rax
    call print_bool
    push qword [rbp-120]
    pop rax
    call print_bool
    push qword [rbp-128]
    pop rax
    call print_bool
    push qword [rbp-136]
    pop rax
    call print_bool
    push qword [rbp-144]
    pop rax
    call print_bool
    push qword [rbp-152]
    pop rax
    call print_bool
    push 1
    push 1
    pop rbx
    pop rax
    test rax, rax
    setne al
    test rbx, rbx
    setne bl
    and al, bl
    movzx rax, al
    push rax
    pop qword [rbp-160]
    push 1
    push 0
    pop rbx
    pop rax
    test rax, rax
    setne al
    test rbx, rbx
    setne bl
    and al, bl
    movzx rax, al
    push rax
    pop qword [rbp-168]
    push 1
    push 0
    pop rbx
    pop rax
    or rax, rbx
    test rax, rax
    setne al
    movzx rax, al
    push rax
    pop qword [rbp-176]
    push 0
    push 0
    pop rbx
    pop rax
    or rax, rbx
    test rax, rax
    setne al
    movzx rax, al
    push rax
    pop qword [rbp-184]
    push 1
    pop rax
    test rax, rax
    sete al
    movzx rax, al
    push rax
    pop qword [rbp-192]
    push qword [rbp-160]
    pop rax
    call print_bool
    push qword [rbp-168]
    pop rax
    call print_bool
    push qword [rbp-176]
    pop rax
    call print_bool
    push qword [rbp-184]
    pop rax
    call print_bool
    push qword [rbp-192]
    pop rax
    call print_bool
    push 42
    pop qword [rbp-200]
    push qword [rbp-200]
    pop rax
    cvtsi2sd xmm0, rax
    sub rsp, 8
    movsd [rsp], xmm0
    pop qword [rbp-208]
    push qword [rbp-208]
    movsd xmm0, [rsp]
    add rsp, 8
    call print_float
    push qword [const_RANGE]
    pop rax
    call print_int
    push qword [rbp-8]
    push 40
    pop rbx
    pop rax
    cmp rax, rbx
    setg al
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
L1:
    push 25
    pop qword [rbp-216]
    push qword [rbp-216]
    push 18
    pop rbx
    pop rax
    cmp rax, rbx
    setge al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L2
    push qword [rbp-216]
    push 21
    pop rbx
    pop rax
    cmp rax, rbx
    setge al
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
L5:
    jmp L3
L2:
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
L3:
    push 0
    pop qword [rbp-224]
L6:
    push qword [rbp-224]
    push 3
    pop rbx
    pop rax
    cmp rax, rbx
    setl al
    movzx rax, al
    push rax
    pop rax
    test rax, rax
    jz L7
    push qword [rbp-224]
    pop rax
    call print_int
    push qword [rbp-224]
    push 1
    pop rbx
    pop rax
    add rax, rbx
    push rax
    pop qword [rbp-224]
    jmp L6
L7:
    push 1
    pop qword [rbp-232]
    push 5
    pop qword [rbp-240]
L8:
    push qword [rbp-232]
    push qword [rbp-240]
    pop rbx
    pop rax
    cmp rax, rbx
    setle al
    movzx rax, al
    test rax, rax
    jz L9
    push qword [rbp-232]
    pop rax
    call print_int
    push qword [rbp-232]
    push 1
    pop rbx
    pop rax
    add rax, rbx
    mov qword [rbp-232], rax
    jmp L8
L9:
    push 42
    pop qword [rbp-248]
    push qword [rbp-248]
    pop rax
    neg rax
    push rax
    pop qword [rbp-256]
    push qword [rbp-256]
    pop rax
    call print_int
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
    mov rax, 60
    xor rdi, rdi
    syscall

print_int:
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    mov rbx, rax
    test rbx, rbx
    jns .positive
    neg rbx
    push rbx
    mov rax, 1
    mov rdi, 1
    mov rsi, minus_sign
    mov rdx, 1
    syscall
    pop rbx
.positive:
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
    add rcx, 30
    mov byte [rcx], 10
    dec rcx
    mov rax, rbx
.extract:
    xor rdx, rdx
    mov rbx, 10
    div rbx
    add dl, 48
    mov [rcx], dl
    dec rcx
    test rax, rax
    jnz .extract
    inc rcx
    mov rax, 1
    mov rdi, 1
    mov rsi, rcx
    mov rdx, num_buffer
    add rdx, 31
    sub rdx, rcx
    syscall
.done:
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    ret

print_int_no_newline:
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    mov rbx, rax
    test rbx, rbx
    jns .positive2
    neg rbx
    push rbx
    mov rax, 1
    mov rdi, 1
    mov rsi, minus_sign
    mov rdx, 1
    syscall
    pop rbx
.positive2:
    test rbx, rbx
    jnz .not_zero2
    mov byte [num_buffer], '0'
    mov rax, 1
    mov rdi, 1
    mov rsi, num_buffer
    mov rdx, 1
    syscall
    jmp .done2
.not_zero2:
    mov rcx, num_buffer
    add rcx, 30
    dec rcx
    mov rax, rbx
.extract2:
    xor rdx, rdx
    mov rbx, 10
    div rbx
    add dl, 48
    mov [rcx], dl
    dec rcx
    test rax, rax
    jnz .extract2
    inc rcx
    mov rax, 1
    mov rdi, 1
    mov rsi, rcx
    mov rdx, num_buffer
    add rdx, 30
    sub rdx, rcx
    syscall
.done2:
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    ret

print_float:
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push r12
    push r13
    
    ; Extract integer part
    cvttsd2si rax, xmm0
    mov r12, rax
    
    ; Print integer part (without newline)
    call print_int_no_newline
    
    ; Print decimal point
    mov rax, 1
    mov rdi, 1
    mov rsi, decimal_point
    mov rdx, 1
    syscall
    
    ; Get fractional part
    cvtsi2sd xmm1, r12
    subsd xmm0, xmm1
    
    ; Make it positive if negative
    pxor xmm2, xmm2
    comisd xmm0, xmm2
    jae .frac_positive
    movsd xmm2, xmm0
    pxor xmm0, xmm0
    subsd xmm0, xmm2
.frac_positive:
    
    ; Multiply by 1000000 to get 6 decimal places
    mov rax, 1000000
    cvtsi2sd xmm1, rax
    mulsd xmm0, xmm1
    cvttsd2si r13, xmm0
    
    ; Zero out buffer for fractional part
    mov rdi, num_buffer
    mov rcx, 6
    xor al, al
    rep stosb
    
    ; Print 6 digits of fractional part
    mov rcx, num_buffer
    add rcx, 5
    mov rbx, 6
.frac_loop:
    mov rax, r13
    xor rdx, rdx
    mov r8, 10
    div r8
    add dl, 48
    mov [rcx], dl
    mov r13, rax
    dec rcx
    dec rbx
    test rbx, rbx
    jnz .frac_loop
    
    ; Print fractional part
    mov rax, 1
    mov rdi, 1
    mov rsi, num_buffer
    mov rdx, 6
    syscall
    
    ; Print newline
    mov rax, 1
    mov rdi, 1
    mov rsi, newline
    mov rdx, 1
    syscall
    
    pop r13
    pop r12
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    ret

print_bool:
    test rax, rax
    jz .print_false
    mov rax, 1
    mov rdi, 1
    mov rsi, true_str
    mov rdx, 5
    syscall
    ret
.print_false:
    mov rax, 1
    mov rdi, 1
    mov rsi, false_str
    mov rdx, 6
    syscall
    ret

section .rodata
    true_str: db 'true', 10
    false_str: db 'false', 10
    minus_sign: db '-'
    decimal_point: db '.'
    newline: db 10

section .rodata
    float0: dq 3.14159
    const_MAX: dq 100
    const_RANGE: dq 100
    const_MIN: dq 0

section .data
    num_buffer times 32 db 0
    str0: db `x is greater than 40`, 10, 0
    str1: db `x is not greater than 40`, 10, 0
    str2: db `Adult 21+`, 10, 0
    str3: db `Adult 18-20`, 10, 0
    str4: db `Minor`, 10, 0
    str5: db `Type system test complete!`, 10, 0
