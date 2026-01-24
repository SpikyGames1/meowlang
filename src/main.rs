use std::collections::HashMap;

// Token types
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Print,
    Let,
    While,
    For,
    To,
    Identifier(String),
    Number(i64),
    String(String),
    Equal,
    Plus,
    Minus,
    Less,
    Greater,
    LeftBrace,
    RightBrace,
    Semicolon,
    Eof,
}

// AST Node types
#[derive(Debug, Clone)]
enum Stmt {
    Print(Expr),
    Let(String, Expr),
    Assign(String, Expr),
    While(Expr, Vec<Stmt>),
    For(String, Expr, Expr, Vec<Stmt>), // for var = start to end { body }
}

#[derive(Debug, Clone)]
enum Expr {
    Number(i64),
    String(String),
    Var(String),
    Binary(Box<Expr>, BinOp, Box<Expr>),
}

#[derive(Debug, Clone)]
enum BinOp {
    Add,
    Sub,
    Less,
    Greater,
}

// Lexer
struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn current(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.current() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_string(&mut self) -> String {
        self.advance(); // skip opening quote
        let mut s = String::new();
        while let Some(c) = self.current() {
            if c == '"' {
                self.advance();
                break;
            }
            s.push(c);
            self.advance();
        }
        s
    }

    fn read_number(&mut self) -> i64 {
        let mut num = String::new();
        while let Some(c) = self.current() {
            if c.is_numeric() {
                num.push(c);
                self.advance();
            } else {
                break;
            }
        }
        num.parse().unwrap()
    }

    fn read_identifier(&mut self) -> String {
        let mut id = String::new();
        while let Some(c) = self.current() {
            if c.is_alphanumeric() || c == '_' {
                id.push(c);
                self.advance();
            } else {
                break;
            }
        }
        id
    }

    fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        match self.current() {
            None => Token::Eof,
            Some('"') => Token::String(self.read_string()),
            Some(c) if c.is_numeric() => Token::Number(self.read_number()),
            Some(c) if c.is_alphabetic() => {
                let id = self.read_identifier();
                match id.as_str() {
                    "print" => Token::Print,
                    "let" => Token::Let,
                    "while" => Token::While,
                    "for" => Token::For,
                    "to" => Token::To,
                    _ => Token::Identifier(id),
                }
            }
            Some('=') => {
                self.advance();
                Token::Equal
            }
            Some('+') => {
                self.advance();
                Token::Plus
            }
            Some('-') => {
                self.advance();
                Token::Minus
            }
            Some('<') => {
                self.advance();
                Token::Less
            }
            Some('>') => {
                self.advance();
                Token::Greater
            }
            Some('{') => {
                self.advance();
                Token::LeftBrace
            }
            Some('}') => {
                self.advance();
                Token::RightBrace
            }
            Some(';') => {
                self.advance();
                Token::Semicolon
            }
            Some(c) => panic!("Unexpected character: {}", c),
        }
    }
}

// Parser
struct Parser {
    lexer: Lexer,
    current: Token,
}

impl Parser {
    fn new(mut lexer: Lexer) -> Self {
        let current = lexer.next_token();
        Parser { lexer, current }
    }

    fn advance(&mut self) {
        self.current = self.lexer.next_token();
    }

    fn parse(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while self.current != Token::Eof {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        match &self.current {
            Token::Print => {
                self.advance();
                let expr = self.parse_expr();
                assert_eq!(self.current, Token::Semicolon);
                self.advance();
                Stmt::Print(expr)
            }
            Token::Let => {
                self.advance();
                if let Token::Identifier(name) = &self.current {
                    let name = name.clone();
                    self.advance();
                    assert_eq!(self.current, Token::Equal);
                    self.advance();
                    let expr = self.parse_expr();
                    assert_eq!(self.current, Token::Semicolon);
                    self.advance();
                    Stmt::Let(name, expr)
                } else {
                    panic!("Expected identifier after let");
                }
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();
                assert_eq!(self.current, Token::Equal);
                self.advance();
                let expr = self.parse_expr();
                assert_eq!(self.current, Token::Semicolon);
                self.advance();
                Stmt::Assign(name, expr)
            }
            Token::While => {
                self.advance();
                let cond = self.parse_expr();
                assert_eq!(self.current, Token::LeftBrace);
                self.advance();
                let mut body = Vec::new();
                while self.current != Token::RightBrace {
                    body.push(self.parse_stmt());
                }
                self.advance();
                Stmt::While(cond, body)
            }
            Token::For => {
                self.advance();
                if let Token::Identifier(var) = &self.current {
                    let var = var.clone();
                    self.advance();
                    assert_eq!(self.current, Token::Equal);
                    self.advance();
                    let start = self.parse_expr();
                    assert_eq!(self.current, Token::To);
                    self.advance();
                    let end = self.parse_expr();
                    assert_eq!(self.current, Token::LeftBrace);
                    self.advance();
                    let mut body = Vec::new();
                    while self.current != Token::RightBrace {
                        body.push(self.parse_stmt());
                    }
                    self.advance();
                    Stmt::For(var, start, end, body)
                } else {
                    panic!("Expected identifier after for");
                }
            }
            _ => panic!("Unexpected token: {:?}", self.current),
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let mut left = self.parse_primary();

        loop {
            let op = match &self.current {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                Token::Less => BinOp::Less,
                Token::Greater => BinOp::Greater,
                _ => break,
            };
            self.advance();
            let right = self.parse_primary();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_primary(&mut self) -> Expr {
        match &self.current.clone() {
            Token::Number(n) => {
                let n = *n;
                self.advance();
                Expr::Number(n)
            }
            Token::String(s) => {
                let s = s.clone();
                self.advance();
                Expr::String(s)
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();
                Expr::Var(name)
            }
            _ => panic!("Unexpected token in expression: {:?}", self.current),
        }
    }
}

// Code Generator
struct CodeGen {
    output: String,
    vars: HashMap<String, i64>,
    var_offset: i64,
    label_counter: usize,
    strings: Vec<String>,
}

impl CodeGen {
    fn new() -> Self {
        CodeGen {
            output: String::new(),
            vars: HashMap::new(),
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

    fn compile(&mut self, stmts: Vec<Stmt>) -> String {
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

        // NOW emit data section (after all code)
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
            Stmt::Assign(name, expr) => {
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
                // for i = start to end { body }
                // Translates to:
                // let i = start;
                // while i <= end {
                //     body;
                //     i = i + 1;
                // }
                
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
                let offset = self.vars.get(&name).expect("Undefined variable");
                self.emit(&format!("    push qword [rbp{}]", offset));
            }
            Expr::Binary(left, op, right) => {
                self.gen_expr(*left);
                self.gen_expr(*right);
                self.emit("    pop rbx");
                self.emit("    pop rax");
                match op {
                    BinOp::Add => self.emit("    add rax, rbx"),
                    BinOp::Sub => self.emit("    sub rax, rbx"),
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
                }
                self.emit("    push rax");
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <input.txt>", args[0]);
        eprintln!("\nExample program:");
        eprintln!("for i = 0 to 10 {{");
        eprintln!("    print i;");
        eprintln!("}}");
        eprintln!("\nOr with while:");
        eprintln!("let x = 0;");
        eprintln!("while x < 5 {{");
        eprintln!("    print x;");
        eprintln!("    x = x + 1;");
        eprintln!("}}");
        std::process::exit(1);
    }
    
    let source = std::fs::read_to_string(&args[1])
        .expect("Failed to read input file");
    
    let lexer = Lexer::new(&source);
    let mut parser = Parser::new(lexer);
    let ast = parser.parse();
    
    let mut codegen = CodeGen::new();
    let asm = codegen.compile(ast);
    
    print!("{}", asm);
    
}
