use crate::ast::{BinOp, Expr, Stmt, Type, UnaryOp};
use crate::lexer::{Lexer, Token};

pub struct Parser {
    lexer: Lexer,
    current: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current = lexer.next_token();
        Parser { lexer, current }
    }

    fn advance(&mut self) {
        self.current = self.lexer.next_token();
    }

    fn parse_type(&mut self) -> Type {
        match &self.current {
            Token::TypeInt => {
                self.advance();
                Type::Int
            }
            Token::TypeFloat => {
                self.advance();
                Type::Float
            }
            Token::TypeBool => {
                self.advance();
                Type::Bool
            }
            Token::TypeString => {
                self.advance();
                Type::String
            }
            _ => panic!("Expected type annotation, got {:?}", self.current),
        }
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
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
                    
                    // Optional type annotation
                    let type_annotation = if self.current == Token::Colon {
                        self.advance();
                        Some(self.parse_type())
                    } else {
                        None
                    };
                    
                    assert_eq!(self.current, Token::Equal);
                    self.advance();
                    let expr = self.parse_expr();
                    assert_eq!(self.current, Token::Semicolon);
                    self.advance();
                    Stmt::Let(name, type_annotation, expr)
                } else {
                    panic!("Expected identifier after let");
                }
            }
            Token::Const => {
                self.advance();

                let name = if let Token::Identifier(name) = &self.current {
                    name.clone()
                } else {
                    panic!("Expected identifier after const");
                };
                self.advance();

                // Optional type annotation
                let type_annotation = if self.current == Token::Colon {
                    self.advance();
                    Some(self.parse_type())
                } else {
                    None
                };

                assert_eq!(self.current, Token::Equal);
                self.advance();

                let expr = self.parse_expr();
                assert_eq!(self.current, Token::Semicolon);
                self.advance();

                Stmt::Const(name, type_annotation, expr)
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
            Token::If => {
                self.advance();
                let cond = self.parse_expr();
                assert_eq!(self.current, Token::LeftBrace);
                self.advance();
                let mut body = Vec::new();
                while self.current != Token::RightBrace {
                    body.push(self.parse_stmt());
                }
                self.advance();
                
                // Check for else
                let else_body = if self.current == Token::Else {
                    self.advance();
                    assert_eq!(self.current, Token::LeftBrace);
                    self.advance();
                    let mut else_stmts = Vec::new();
                    while self.current != Token::RightBrace {
                        else_stmts.push(self.parse_stmt());
                    }
                    self.advance();
                    Some(else_stmts)
                } else {
                    None
                };
                
                Stmt::If(cond, body, else_body)
            }
            _ => panic!("Unexpected token: {:?}", self.current),
        }
    }

    fn parse_expr(&mut self) -> Expr {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Expr {
        let mut left = self.parse_and();

        while self.current == Token::Or {
            self.advance();
            let right = self.parse_and();
            left = Expr::Binary(Box::new(left), BinOp::Or, Box::new(right));
        }

        left
    }

    fn parse_and(&mut self) -> Expr {
        let mut left = self.parse_equality();

        while self.current == Token::And {
            self.advance();
            let right = self.parse_equality();
            left = Expr::Binary(Box::new(left), BinOp::And, Box::new(right));
        }

        left
    }

    fn parse_equality(&mut self) -> Expr {
        let mut left = self.parse_comparison();

        loop {
            let op = match &self.current {
                Token::EqualEqual => BinOp::Equal,
                Token::NotEqual => BinOp::NotEqual,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut left = self.parse_additive();

        loop {
            let op = match &self.current {
                Token::Less => BinOp::Less,
                Token::Greater => BinOp::Greater,
                Token::LessEq => BinOp::LessEq,
                Token::GreaterEq => BinOp::GreaterEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_additive(&mut self) -> Expr {
        let mut left = self.parse_multiplicative();

        loop {
            let op = match &self.current {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_multiplicative(&mut self) -> Expr {
        let mut left = self.parse_unary();

        loop {
            let op = match &self.current {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary();
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_unary(&mut self) -> Expr {
        if self.current == Token::Not {
            self.advance();
            let expr = self.parse_unary();
            return Expr::Unary(UnaryOp::Not, Box::new(expr));
        }
        if self.current == Token::Minus {
            self.advance();
            let expr = self.parse_unary();
            return Expr::Unary(UnaryOp::Neg, Box::new(expr));
        }
        self.parse_cast()
    }

    fn parse_cast(&mut self) -> Expr {
        let mut expr = self.parse_primary();
        
        // Handle type casting: expr as type
        if self.current == Token::As {
            self.advance();
            let target_type = self.parse_type();
            expr = Expr::Cast(Box::new(expr), target_type);
        }
        
        expr
    }

fn parse_primary(&mut self) -> Expr {
    match &self.current.clone() {
        Token::IntLiteral(n) => {
            let n = *n;
            self.advance();
            Expr::Int(n)
        }
        Token::FloatLiteral(f) => {
            let f = *f;
            self.advance();
            Expr::Float(f)
        }
        Token::StringLiteral(s) => {
            let s = s.clone();
            self.advance();
            Expr::String(s)
        }
        Token::True => {
            self.advance();
            Expr::Bool(true)
        }
        Token::False => {
            self.advance();
            Expr::Bool(false)
        }
        Token::Identifier(name) => {
            let name = name.clone();
            self.advance();
            Expr::Var(name)
        }
        Token::LeftParen => {
            self.advance(); // consume '('
            let expr = self.parse_expr();
            assert_eq!(self.current, Token::RightParen);
            self.advance(); // consume ')'
            expr
        }
        _ => panic!("Unexpected token in expression: {:?}", self.current),
    }
}
}
