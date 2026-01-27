use crate::ast::{BinOp, Expr, Stmt, Type, UnaryOp};
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
}

pub struct CodeGen {
    output: String,
    vars: HashMap<String, (i64, Type)>, // (offset, type)
    consts: HashMap<String, (Value, Type)>, // (value, type)
    var_offset: i64,
    label_counter: usize,
    strings: Vec<String>,
    float_counter: usize,
    float_literals: Vec<f64>,
}

impl CodeGen {
    pub fn new() -> Self {
        CodeGen {
            output: String::new(),
            vars: HashMap::new(),
            consts: HashMap::new(),
            var_offset: 0,
            label_counter: 0,
            strings: Vec::new(),
            float_counter: 0,
            float_literals: Vec::new(),
        }
    }

    fn gen_label(&mut self) -> String {
        let label = format!("L{}", self.label_counter);
        self.label_counter += 1;
        label
    }

    fn emit(&mut self, code: &str) {
        self.output.push_str(code);
        self.output.push('\n');
    }

    fn infer_expr_type(&self, expr: &Expr) -> Type {
        match expr {
            Expr::Int(_) => Type::Int,
            Expr::Float(_) => Type::Float,
            Expr::Bool(_) => Type::Bool,
            Expr::String(_) => Type::String,
            Expr::Var(name) => {
                if let Some((_, ty)) = self.vars.get(name) {
                    ty.clone()
                } else if let Some((_, ty)) = self.consts.get(name) {
                    ty.clone()
                } else {
                    panic!("Undefined variable '{}'", name);
                }
            }
            Expr::Binary(left, op, _right) => {
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                        // Arithmetic operators return the type of the operands
                        // (with float promotion if mixed)
                        self.infer_expr_type(left)
                    }
                    BinOp::Less | BinOp::Greater | BinOp::LessEq | BinOp::GreaterEq |
                    BinOp::Equal | BinOp::NotEqual | BinOp::And | BinOp::Or => Type::Bool,
                }
            }
            Expr::Unary(op, _) => {
                match op {
                    UnaryOp::Not => Type::Bool,
                    UnaryOp::Neg => Type::Int, // Could be float, but we'll default to int
                }
            }
            Expr::Cast(_, target_type) => target_type.clone(),
        }
    }

    pub fn compile(&mut self, stmts: Vec<Stmt>) -> String {
        self.emit("global _start");
        self.emit("section .text");
        self.emit("_start:");
        self.emit("    push rbp");
        self.emit("    mov rbp, rsp");
        self.emit("    sub rsp, 2048");

        for stmt in stmts {
            self.gen_stmt(stmt);
        }

        self.emit("    mov rax, 60");
        self.emit("    xor rdi, rdi");
        self.emit("    syscall");
        
        // Helper functions
        self.emit_print_functions();
        
        // Data sections
        self.emit("");
        self.emit("section .rodata");
        
        // Emit float literals
        if !self.float_literals.is_empty() {
            let float_literals = self.float_literals.clone();
            for (i, f) in float_literals.iter().enumerate() {
                self.emit(&format!("    float{}: dq {}", i, f));
            }
        }
        
        // Emit constants
        if !self.consts.is_empty() {
            let consts = self.consts.clone();
            for (name, (value, ty)) in consts.iter() {
                match (value, ty) {
                    (Value::Int(v), Type::Int) => {
                        self.emit(&format!("    const_{}: dq {}", name, v));
                    }
                    (Value::Float(v), Type::Float) => {
                        self.emit(&format!("    const_{}: dq {}", name, v));
                    }
                    (Value::Bool(v), Type::Bool) => {
                        self.emit(&format!("    const_{}: dq {}", name, if *v { 1 } else { 0 }));
                    }
                    _ => panic!("Type mismatch in constant"),
                }
            }
        }
        
        self.emit("");
        self.emit("section .data");
        self.emit("    num_buffer times 32 db 0");
        
        if !self.strings.is_empty() {
            let strings = self.strings.clone();
            for (i, s) in strings.iter().enumerate() {
                self.emit(&format!("    str{}: db `{}`, 10, 0", i, s));
            }
        }

        self.output.clone()
    }

    fn emit_print_functions(&mut self) {
        self.emit("");
        self.emit("print_int:");
        self.emit("    push rbx");
        self.emit("    push rcx");
        self.emit("    push rdx");
        self.emit("    push rsi");
        self.emit("    push rdi");
        self.emit("    mov rbx, rax");
        self.emit("    test rbx, rbx");
        self.emit("    jns .positive");
        self.emit("    neg rbx");
        self.emit("    push rbx");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, minus_sign");
        self.emit("    mov rdx, 1");
        self.emit("    syscall");
        self.emit("    pop rbx");
        self.emit(".positive:");
        self.emit("    test rbx, rbx");
        self.emit("    jnz .not_zero");
        self.emit("    mov byte [num_buffer], '0'");
        self.emit("    mov byte [num_buffer+1], 10");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, num_buffer");
        self.emit("    mov rdx, 2");
        self.emit("    syscall");
        self.emit("    jmp .done");
        self.emit(".not_zero:");
        self.emit("    mov rcx, num_buffer");
        self.emit("    add rcx, 30");
        self.emit("    mov byte [rcx], 10");
        self.emit("    dec rcx");
        self.emit("    mov rax, rbx");
        self.emit(".extract:");
        self.emit("    xor rdx, rdx");
        self.emit("    mov rbx, 10");
        self.emit("    div rbx");
        self.emit("    add dl, 48");
        self.emit("    mov [rcx], dl");
        self.emit("    dec rcx");
        self.emit("    test rax, rax");
        self.emit("    jnz .extract");
        self.emit("    inc rcx");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, rcx");
        self.emit("    mov rdx, num_buffer");
        self.emit("    add rdx, 31");
        self.emit("    sub rdx, rcx");
        self.emit("    syscall");
        self.emit(".done:");
        self.emit("    pop rdi");
        self.emit("    pop rsi");
        self.emit("    pop rdx");
        self.emit("    pop rcx");
        self.emit("    pop rbx");
        self.emit("    ret");

        self.emit("");
        self.emit("print_int_no_newline:");
        self.emit("    push rbx");
        self.emit("    push rcx");
        self.emit("    push rdx");
        self.emit("    push rsi");
        self.emit("    push rdi");
        self.emit("    mov rbx, rax");
        self.emit("    test rbx, rbx");
        self.emit("    jns .positive2");
        self.emit("    neg rbx");
        self.emit("    push rbx");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, minus_sign");
        self.emit("    mov rdx, 1");
        self.emit("    syscall");
        self.emit("    pop rbx");
        self.emit(".positive2:");
        self.emit("    test rbx, rbx");
        self.emit("    jnz .not_zero2");
        self.emit("    mov byte [num_buffer], '0'");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, num_buffer");
        self.emit("    mov rdx, 1");
        self.emit("    syscall");
        self.emit("    jmp .done2");
        self.emit(".not_zero2:");
        self.emit("    mov rcx, num_buffer");
        self.emit("    add rcx, 30");
        self.emit("    dec rcx");
        self.emit("    mov rax, rbx");
        self.emit(".extract2:");
        self.emit("    xor rdx, rdx");
        self.emit("    mov rbx, 10");
        self.emit("    div rbx");
        self.emit("    add dl, 48");
        self.emit("    mov [rcx], dl");
        self.emit("    dec rcx");
        self.emit("    test rax, rax");
        self.emit("    jnz .extract2");
        self.emit("    inc rcx");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, rcx");
        self.emit("    mov rdx, num_buffer");
        self.emit("    add rdx, 30");
        self.emit("    sub rdx, rcx");
        self.emit("    syscall");
        self.emit(".done2:");
        self.emit("    pop rdi");
        self.emit("    pop rsi");
        self.emit("    pop rdx");
        self.emit("    pop rcx");
        self.emit("    pop rbx");
        self.emit("    ret");

        self.emit("");
        self.emit("print_float:");
        self.emit("    push rbx");
        self.emit("    push rcx");
        self.emit("    push rdx");
        self.emit("    push rsi");
        self.emit("    push rdi");
        self.emit("    push r12");
        self.emit("    push r13");
        self.emit("    ");
        self.emit("    ; Extract integer part");
        self.emit("    cvttsd2si rax, xmm0");
        self.emit("    mov r12, rax");
        self.emit("    ");
        self.emit("    ; Print integer part (without newline)");
        self.emit("    call print_int_no_newline");
        self.emit("    ");
        self.emit("    ; Print decimal point");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, decimal_point");
        self.emit("    mov rdx, 1");
        self.emit("    syscall");
        self.emit("    ");
        self.emit("    ; Get fractional part");
        self.emit("    cvtsi2sd xmm1, r12");
        self.emit("    subsd xmm0, xmm1");
        self.emit("    ");
        self.emit("    ; Make it positive if negative");
        self.emit("    pxor xmm2, xmm2");
        self.emit("    comisd xmm0, xmm2");
        self.emit("    jae .frac_positive");
        self.emit("    movsd xmm2, xmm0");
        self.emit("    pxor xmm0, xmm0");
        self.emit("    subsd xmm0, xmm2");
        self.emit(".frac_positive:");
        self.emit("    ");
        self.emit("    ; Multiply by 1000000 to get 6 decimal places");
        self.emit("    mov rax, 1000000");
        self.emit("    cvtsi2sd xmm1, rax");
        self.emit("    mulsd xmm0, xmm1");
        self.emit("    cvttsd2si r13, xmm0");
        self.emit("    ");
        self.emit("    ; Zero out buffer for fractional part");
        self.emit("    mov rdi, num_buffer");
        self.emit("    mov rcx, 6");
        self.emit("    xor al, al");
        self.emit("    rep stosb");
        self.emit("    ");
        self.emit("    ; Print 6 digits of fractional part");
        self.emit("    mov rcx, num_buffer");
        self.emit("    add rcx, 5");
        self.emit("    mov rbx, 6");
        self.emit(".frac_loop:");
        self.emit("    mov rax, r13");
        self.emit("    xor rdx, rdx");
        self.emit("    mov r8, 10");
        self.emit("    div r8");
        self.emit("    add dl, 48");
        self.emit("    mov [rcx], dl");
        self.emit("    mov r13, rax");
        self.emit("    dec rcx");
        self.emit("    dec rbx");
        self.emit("    test rbx, rbx");
        self.emit("    jnz .frac_loop");
        self.emit("    ");
        self.emit("    ; Print fractional part");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, num_buffer");
        self.emit("    mov rdx, 6");
        self.emit("    syscall");
        self.emit("    ");
        self.emit("    ; Print newline");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, newline");
        self.emit("    mov rdx, 1");
        self.emit("    syscall");
        self.emit("    ");
        self.emit("    pop r13");
        self.emit("    pop r12");
        self.emit("    pop rdi");
        self.emit("    pop rsi");
        self.emit("    pop rdx");
        self.emit("    pop rcx");
        self.emit("    pop rbx");
        self.emit("    ret");

        self.emit("");
        self.emit("print_bool:");
        self.emit("    test rax, rax");
        self.emit("    jz .print_false");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, true_str");
        self.emit("    mov rdx, 5");
        self.emit("    syscall");
        self.emit("    ret");
        self.emit(".print_false:");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, false_str");
        self.emit("    mov rdx, 6");
        self.emit("    syscall");
        self.emit("    ret");
        
        // Add string literals for true/false and minus sign
        self.emit("");
        self.emit("section .rodata");
        self.emit("    true_str: db 'true', 10");
        self.emit("    false_str: db 'false', 10");
        self.emit("    minus_sign: db '-'");
        self.emit("    decimal_point: db '.'");
        self.emit("    newline: db 10");
    }

    fn gen_stmt(&mut self, stmt: Stmt) {
        match stmt {
            Stmt::Print(expr) => {
                let expr_type = self.infer_expr_type(&expr);
                self.gen_expr(expr.clone(), &expr_type);
                
                match expr_type {
                    Type::String => {
                        self.emit("    pop rsi");
                        self.emit("    mov rdi, rsi");
                        self.emit("    xor rcx, rcx");
                        self.emit(".strlen_loop:");
                        self.emit("    cmp byte [rdi], 0");
                        self.emit("    je .strlen_done");
                        self.emit("    inc rdi");
                        self.emit("    inc rcx");
                        self.emit("    jmp .strlen_loop");
                        self.emit(".strlen_done:");
                        self.emit("    mov rdx, rcx");
                        self.emit("    mov rax, 1");
                        self.emit("    mov rdi, 1");
                        self.emit("    syscall");
                    }
                    Type::Int => {
                        self.emit("    pop rax");
                        self.emit("    call print_int");
                    }
                    Type::Float => {
                        self.emit("    movsd xmm0, [rsp]");
                        self.emit("    add rsp, 8");
                        self.emit("    call print_float");
                    }
                    Type::Bool => {
                        self.emit("    pop rax");
                        self.emit("    call print_bool");
                    }
                    Type::Void => panic!("Cannot print void type"),
                }
            }
            Stmt::Let(name, type_annotation, expr) => {
                let expr_type = type_annotation.clone().unwrap_or_else(|| self.infer_expr_type(&expr));
                self.gen_expr(expr, &expr_type);
                self.var_offset -= 8;
                self.vars.insert(name, (self.var_offset, expr_type));
                self.emit(&format!("    pop qword [rbp{}]", self.var_offset));
            }
            Stmt::Const(name, type_annotation, expr) => {
                let expr_type = type_annotation.clone().unwrap_or_else(|| self.infer_expr_type(&expr));
                let value = self.eval_const_expr(&expr);
                self.consts.insert(name, (value, expr_type));
            }
            Stmt::Assign(name, expr) => {
                if self.consts.contains_key(&name) {
                    panic!("Cannot assign to constant '{}'", name);
                }
                
                let (offset, var_type) = self.vars.get(&name)
                    .expect("Undefined variable")
                    .clone();
                self.gen_expr(expr, &var_type);
                self.emit(&format!("    pop qword [rbp{}]", offset));
            }
            Stmt::While(cond, body) => {
                let start = self.gen_label();
                let end = self.gen_label();
                self.emit(&format!("{}:", start));
                self.gen_expr(cond, &Type::Bool);
                self.emit("    pop rax");
                self.emit("    test rax, rax");
                self.emit(&format!("    jz {}", end));
                for stmt in body {
                    self.gen_stmt(stmt);
                }
                self.emit(&format!("    jmp {}", start));
                self.emit(&format!("{}:", end));
            }
            Stmt::For(var, start_expr, end_expr, body) => {
                self.gen_expr(start_expr, &Type::Int);
                if !self.vars.contains_key(&var) {
                    self.var_offset -= 8;
                    self.vars.insert(var.clone(), (self.var_offset, Type::Int));
                }
                let (var_offset, _) = *self.vars.get(&var).unwrap();
                self.emit(&format!("    pop qword [rbp{}]", var_offset));
                
                self.gen_expr(end_expr, &Type::Int);
                self.var_offset -= 8;
                let end_offset = self.var_offset;
                self.emit(&format!("    pop qword [rbp{}]", end_offset));
                
                let start = self.gen_label();
                let end_label = self.gen_label();
                
                self.emit(&format!("{}:", start));
                self.emit(&format!("    push qword [rbp{}]", var_offset));
                self.emit(&format!("    push qword [rbp{}]", end_offset));
                self.emit("    pop rbx");
                self.emit("    pop rax");
                self.emit("    cmp rax, rbx");
                self.emit("    setle al");
                self.emit("    movzx rax, al");
                self.emit("    test rax, rax");
                self.emit(&format!("    jz {}", end_label));
                
                for stmt in body {
                    self.gen_stmt(stmt);
                }
                
                self.emit(&format!("    push qword [rbp{}]", var_offset));
                self.emit("    push 1");
                self.emit("    pop rbx");
                self.emit("    pop rax");
                self.emit("    add rax, rbx");
                self.emit(&format!("    mov qword [rbp{}], rax", var_offset));
                
                self.emit(&format!("    jmp {}", start));
                self.emit(&format!("{}:", end_label));
            }
            Stmt::If(cond, body, else_body) => {
                let else_label = self.gen_label();
                let end_label = self.gen_label();
                
                self.gen_expr(cond, &Type::Bool);
                self.emit("    pop rax");
                self.emit("    test rax, rax");
                self.emit(&format!("    jz {}", else_label));
                
                for stmt in body {
                    self.gen_stmt(stmt);
                }
                self.emit(&format!("    jmp {}", end_label));
                
                self.emit(&format!("{}:", else_label));
                if let Some(else_stmts) = else_body {
                    for stmt in else_stmts {
                        self.gen_stmt(stmt);
                    }
                }
                
                self.emit(&format!("{}:", end_label));
            }
        }
    }

    fn gen_expr(&mut self, expr: Expr, expected_type: &Type) {
        match expr {
            Expr::Int(n) => {
                if *expected_type == Type::Float {
                    // Convert int to float
                    let idx = self.float_literals.len();
                    self.float_literals.push(n as f64);
                    self.emit(&format!("    push qword [float{}]", idx));
                } else {
                    self.emit(&format!("    push {}", n));
                }
            }
            Expr::Float(f) => {
                let idx = self.float_literals.len();
                self.float_literals.push(f);
                self.emit(&format!("    push qword [float{}]", idx));
            }
            Expr::Bool(b) => {
                self.emit(&format!("    push {}", if b { 1 } else { 0 }));
            }
            Expr::String(s) => {
                let idx = self.strings.len();
                self.strings.push(s);
                self.emit(&format!("    push str{}", idx));
            }
            Expr::Var(name) => {
                if let Some((offset, _)) = self.vars.get(&name) {
                    self.emit(&format!("    push qword [rbp{}]", offset));
                } else if self.consts.contains_key(&name) {
                    self.emit(&format!("    push qword [const_{}]", name));
                } else {
                    panic!("Undefined variable '{}'", name);
                }
            }
            Expr::Binary(left, op, right) => {
                let left_type = self.infer_expr_type(&left);
                let right_type = self.infer_expr_type(&right);
                
                self.gen_expr(*left, &left_type);
                self.gen_expr(*right, &right_type);
                
                self.emit("    pop rbx");
                self.emit("    pop rax");
                
                match op {
                    BinOp::Add => self.emit("    add rax, rbx"),
                    BinOp::Sub => self.emit("    sub rax, rbx"),
                    BinOp::Mul => self.emit("    imul rax, rbx"),
                    BinOp::Div => {
                        self.emit("    cqo");
                        self.emit("    idiv rbx");
                    }
                    BinOp::Mod => {
                        self.emit("    cqo");
                        self.emit("    idiv rbx");
                        self.emit("    mov rax, rdx");
                    }
                    BinOp::Less => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    setl al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::Greater => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    setg al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::LessEq => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    setle al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::GreaterEq => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    setge al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::Equal => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    sete al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::NotEqual => {
                        self.emit("    cmp rax, rbx");
                        self.emit("    setne al");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::And => {
                        self.emit("    test rax, rax");
                        self.emit("    setne al");
                        self.emit("    test rbx, rbx");
                        self.emit("    setne bl");
                        self.emit("    and al, bl");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::Or => {
                        self.emit("    or rax, rbx");
                        self.emit("    test rax, rax");
                        self.emit("    setne al");
                        self.emit("    movzx rax, al");
                    }
                }
                self.emit("    push rax");
            }
            Expr::Unary(op, expr) => {
                let expr_type = self.infer_expr_type(&expr);
                self.gen_expr(*expr, &expr_type);
                self.emit("    pop rax");
                match op {
                    UnaryOp::Not => {
                        self.emit("    test rax, rax");
                        self.emit("    sete al");
                        self.emit("    movzx rax, al");
                    }
                    UnaryOp::Neg => {
                        self.emit("    neg rax");
                    }
                }
                self.emit("    push rax");
            }
            Expr::Cast(expr, target_type) => {
                let source_type = self.infer_expr_type(&expr);
                self.gen_expr(*expr, &source_type);
                
                // Handle type conversions
                match (&source_type, &target_type) {
                    (Type::Int, Type::Float) => {
                        self.emit("    pop rax");
                        self.emit("    cvtsi2sd xmm0, rax");
                        self.emit("    sub rsp, 8");
                        self.emit("    movsd [rsp], xmm0");
                    }
                    (Type::Float, Type::Int) => {
                        self.emit("    movsd xmm0, [rsp]");
                        self.emit("    cvttsd2si rax, xmm0");
                        self.emit("    mov [rsp], rax");
                    }
                    (Type::Int, Type::Bool) => {
                        self.emit("    pop rax");
                        self.emit("    test rax, rax");
                        self.emit("    setne al");
                        self.emit("    movzx rax, al");
                        self.emit("    push rax");
                    }
                    (Type::Bool, Type::Int) => {
                        // Bool is already 0 or 1, no conversion needed
                    }
                    _ => {
                        // No conversion needed or not supported
                    }
                }
            }
        }
    }

    fn eval_const_expr(&self, expr: &Expr) -> Value {
        match expr {
            Expr::Int(n) => Value::Int(*n),
            Expr::Float(f) => Value::Float(*f),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Var(name) => {
                if let Some((value, _)) = self.consts.get(name) {
                    value.clone()
                } else {
                    panic!("Constant '{}' references undefined or non-constant variable", name);
                }
            }
            Expr::Binary(left, op, right) => {
                let left_val = self.eval_const_expr(left);
                let right_val = self.eval_const_expr(right);
                
                match (left_val, right_val) {
                    (Value::Int(l), Value::Int(r)) => {
                        Value::Int(match op {
                            BinOp::Add => l + r,
                            BinOp::Sub => l - r,
                            BinOp::Mul => l * r,
                            BinOp::Div => {
                                if r == 0 {
                                    panic!("Division by zero in constant expression");
                                }
                                l / r
                            }
                            BinOp::Mod => l % r,
                            BinOp::Less => if l < r { 1 } else { 0 },
                            BinOp::Greater => if l > r { 1 } else { 0 },
                            BinOp::LessEq => if l <= r { 1 } else { 0 },
                            BinOp::GreaterEq => if l >= r { 1 } else { 0 },
                            BinOp::Equal => if l == r { 1 } else { 0 },
                            BinOp::NotEqual => if l != r { 1 } else { 0 },
                            BinOp::And => if l != 0 && r != 0 { 1 } else { 0 },
                            BinOp::Or => if l != 0 || r != 0 { 1 } else { 0 },
                        })
                    }
                    (Value::Float(l), Value::Float(r)) => {
                        Value::Float(match op {
                            BinOp::Add => l + r,
                            BinOp::Sub => l - r,
                            BinOp::Mul => l * r,
                            BinOp::Div => l / r,
                            _ => panic!("Unsupported operation for float constants"),
                        })
                    }
                    _ => panic!("Type mismatch in constant expression"),
                }
            }
            Expr::Unary(op, expr) => {
                let val = self.eval_const_expr(expr);
                match (op, val) {
                    (UnaryOp::Not, Value::Int(v)) => Value::Int(if v == 0 { 1 } else { 0 }),
                    (UnaryOp::Not, Value::Bool(b)) => Value::Bool(!b),
                    (UnaryOp::Neg, Value::Int(v)) => Value::Int(-v),
                    (UnaryOp::Neg, Value::Float(v)) => Value::Float(-v),
                    _ => panic!("Invalid unary operation in constant expression"),
                }
            }
            Expr::Cast(expr, target_type) => {
                let val = self.eval_const_expr(expr);
                match (val, target_type) {
                    (Value::Int(i), Type::Float) => Value::Float(i as f64),
                    (Value::Float(f), Type::Int) => Value::Int(f as i64),
                    (Value::Int(i), Type::Bool) => Value::Bool(i != 0),
                    (Value::Bool(b), Type::Int) => Value::Int(if b { 1 } else { 0 }),
                    (v, _) => v, // No conversion needed
                }
            }
            Expr::String(_) => panic!("Strings cannot be used in constant expressions"),
        }
    }
}
