use crate::ast::{BinOp, Expr, Stmt, UnaryOp};
use std::collections::HashMap;

pub struct CodeGen {
    output: String,
    vars: HashMap<String, i64>,
    consts: HashMap<String, i64>,
    var_offset: i64,
    label_counter: usize,
    strings: Vec<String>,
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
        
        // Add print_number function (still in .text section)
        self.emit("");
        self.emit("print_number:");
        self.emit("    push rax");
        self.emit("    push rbx");
        self.emit("    push rcx");
        self.emit("    push rdx");
        self.emit("    mov rbx, rax");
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
        self.emit("    add rcx, 19");
        self.emit("    mov byte [rcx], 10");
        self.emit("    dec rcx");
        self.emit("    mov rax, rbx");
        self.emit(".extract:");
        self.emit("    mov rdx, 0");
        self.emit("    mov rbx, 10");
        self.emit("    div rbx");
        self.emit("    add dl, 48");
        self.emit("    mov [rcx], dl");
        self.emit("    dec rcx");
        self.emit("    cmp rax, 0");
        self.emit("    jne .extract");
        self.emit("    inc rcx");
        self.emit("    mov rax, 1");
        self.emit("    mov rdi, 1");
        self.emit("    mov rsi, rcx");
        self.emit("    mov rdx, num_buffer");
        self.emit("    add rdx, 20");
        self.emit("    sub rdx, rcx");
        self.emit("    syscall");
        self.emit(".done:");
        self.emit("    pop rdx");
        self.emit("    pop rcx");
        self.emit("    pop rbx");
        self.emit("    pop rax");
        self.emit("    ret");

        // NOW emit data sections (after all code)
        self.emit("");
        self.emit("section .rodata");
        
        // Emit constants in read-only data section
        if !self.consts.is_empty() {
            let consts = self.consts.clone();
            for (name, value) in consts.iter() {
                self.emit(&format!("    const_{}: dq {}", name, value));
            }
        }
        
        self.emit("");
        self.emit("section .data");
        self.emit("    num_buffer times 20 db 0");
        
        if !self.strings.is_empty() {
            let strings = self.strings.clone();
            for (i, s) in strings.iter().enumerate() {
                self.emit(&format!("    str{}: db `{}`, 10, 0", i, s));
            }
        }

        self.output.clone()
    }

    fn gen_stmt(&mut self, stmt: Stmt) {
        match stmt {
            Stmt::Print(expr) => {
                self.gen_expr(expr.clone());
                match expr {
                    Expr::String(_) => {
                        // String - calculate length by finding null terminator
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
                    _ => {
                        // Number - proper multi-digit print
                        self.emit("    pop rax");
                        self.emit("    call print_number");
                    }
                }
            }
            Stmt::Let(name, expr) => {
                self.gen_expr(expr);
                self.var_offset -= 8;
                self.vars.insert(name, self.var_offset);
                self.emit(&format!("    pop qword [rbp{}]", self.var_offset));
            }
            Stmt::Const(name, expr) => {
                // Evaluate the constant expression at compile time
                let value = self.eval_const_expr(&expr);
                self.consts.insert(name, value);
            }
            Stmt::Assign(name, expr) => {
                if self.consts.contains_key(&name) {
                    panic!("Cannot assign to constant '{}'", name);
                }
                
                self.gen_expr(expr);
                let offset = self.vars.get(&name).expect("Undefined variable");
                self.emit(&format!("    pop qword [rbp{}]", offset));
            }
            Stmt::While(cond, body) => {
                let start = self.gen_label();
                let end = self.gen_label();
                self.emit(&format!("{}:", start));
                self.gen_expr(cond);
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
                // Initialize loop variable
                self.gen_expr(start_expr);
                if !self.vars.contains_key(&var) {
                    self.var_offset -= 8;
                    self.vars.insert(var.clone(), self.var_offset);
                }
                let var_offset = *self.vars.get(&var).unwrap();
                self.emit(&format!("    pop qword [rbp{}]", var_offset));
                
                // Store end value in a temp var
                self.gen_expr(end_expr);
                self.var_offset -= 8;
                let end_offset = self.var_offset;
                self.emit(&format!("    pop qword [rbp{}]", end_offset));
                
                let start = self.gen_label();
                let end_label = self.gen_label();
                
                self.emit(&format!("{}:", start));
                // Check if i <= end
                self.emit(&format!("    push qword [rbp{}]", var_offset));
                self.emit(&format!("    push qword [rbp{}]", end_offset));
                self.emit("    pop rbx");
                self.emit("    pop rax");
                self.emit("    cmp rax, rbx");
                self.emit("    setle al");
                self.emit("    movzx rax, al");
                self.emit("    test rax, rax");
                self.emit(&format!("    jz {}", end_label));
                
                // Execute body
                for stmt in body {
                    self.gen_stmt(stmt);
                }
                
                // Increment i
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
                
                // Evaluate condition
                self.gen_expr(cond);
                self.emit("    pop rax");
                self.emit("    test rax, rax");
                self.emit(&format!("    jz {}", else_label));
                
                // If body
                for stmt in body {
                    self.gen_stmt(stmt);
                }
                self.emit(&format!("    jmp {}", end_label));
                
                // Else body (if present)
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

    fn gen_expr(&mut self, expr: Expr) {
        match expr {
            Expr::Number(n) => {
                self.emit(&format!("    push {}", n));
            }
            Expr::String(s) => {
                let idx = self.strings.len();
                self.strings.push(s);
                self.emit(&format!("    push str{}", idx));
            }
            Expr::Var(name) => {
                if let Some(offset) = self.vars.get(&name) {
                    self.emit(&format!("    push qword [rbp{}]", offset));
                } else if self.consts.contains_key(&name) {
                    self.emit(&format!("    push qword [const_{}]", name));
                } else {
                    panic!("Undefined variable '{}'", name);
                }
            }
            Expr::Binary(left, op, right) => {
                self.gen_expr(*left);
                self.gen_expr(*right);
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
                        // Logical AND: both operands must be non-zero
                        self.emit("    test rax, rax");
                        self.emit("    setne al");
                        self.emit("    test rbx, rbx");
                        self.emit("    setne bl");
                        self.emit("    and al, bl");
                        self.emit("    movzx rax, al");
                    }
                    BinOp::Or => {
                        // Logical OR: at least one operand must be non-zero
                        self.emit("    or rax, rbx");
                        self.emit("    test rax, rax");
                        self.emit("    setne al");
                        self.emit("    movzx rax, al");
                    }
                }
                self.emit("    push rax");
            }
            Expr::Unary(op, expr) => {
                self.gen_expr(*expr);
                self.emit("    pop rax");
                match op {
                    UnaryOp::Not => {
                        self.emit("    test rax, rax");
                        self.emit("    sete al");
                        self.emit("    movzx rax, al");
                    }
                }
                self.emit("    push rax");
            }
        }
    }

    // Evaluate constant expressions at compile time
    fn eval_const_expr(&self, expr: &Expr) -> i64 {
        match expr {
            Expr::Number(n) => *n,
            Expr::Var(name) => {
                if let Some(value) = self.consts.get(name) {
                    *value
                } else {
                    panic!("Constant '{}' references undefined or non-constant variable", name);
                }
            }
            Expr::Binary(left, op, right) => {
                let left_val = self.eval_const_expr(left);
                let right_val = self.eval_const_expr(right);
                match op {
                    BinOp::Add => left_val + right_val,
                    BinOp::Sub => left_val - right_val,
                    BinOp::Mul => left_val * right_val,
                    BinOp::Div => {
                        if right_val == 0 {
                            panic!("Division by zero in constant expression");
                        }
                        left_val / right_val
                    }
                    BinOp::Less => if left_val < right_val { 1 } else { 0 },
                    BinOp::Greater => if left_val > right_val { 1 } else { 0 },
                    BinOp::Equal => if left_val == right_val { 1 } else { 0 },
                    BinOp::NotEqual => if left_val != right_val { 1 } else { 0 },
                    BinOp::And => if left_val != 0 && right_val != 0 { 1 } else { 0 },
                    BinOp::Or => if left_val != 0 || right_val != 0 { 1 } else { 0 },
                }
            }
            Expr::Unary(op, expr) => {
                let val = self.eval_const_expr(expr);
                match op {
                    UnaryOp::Not => if val == 0 { 1 } else { 0 },
                }
            }
            Expr::String(_) => panic!("Strings cannot be used in constant expressions"),
        }
    }
}
