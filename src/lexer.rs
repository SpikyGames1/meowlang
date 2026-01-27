// Token types
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Print,
    Let,
    While,
    For,
    To,
    If,
    Else,
    Const,
    As,
    // Type keywords
    TypeInt,
    TypeFloat,
    TypeBool,
    TypeString,
    // Literals
    Identifier(String),
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    True,
    False,
    // Operators
    Equal,
    EqualEqual,
    NotEqual,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    And,
    Or,
    Not,
    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Colon,
    Semicolon,
    Eof,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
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

    fn skip_comment(&mut self) {
        // Skip single-line comment: //
        if self.current() == Some('/') {
            self.advance();
            if self.current() == Some('/') {
                self.advance();
                // Skip until newline
                while let Some(c) = self.current() {
                    if c == '\n' {
                        self.advance();
                        break;
                    }
                    self.advance();
                }
                return;
            } else if self.current() == Some('*') {
                // Multi-line comment: /* */
                self.advance();
                loop {
                    match self.current() {
                        None => break, // EOF
                        Some('*') => {
                            self.advance();
                            if self.current() == Some('/') {
                                self.advance();
                                break;
                            }
                        }
                        Some(_) => self.advance(),
                    }
                }
                return;
            } else {
                // Not a comment, rewind
                self.pos -= 1;
            }
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            let old_pos = self.pos;
            self.skip_whitespace();
            self.skip_comment();
            // If position didn't change, we're done
            if old_pos == self.pos {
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

    fn read_number(&mut self) -> Token {
        let mut num = String::new();
        let mut is_float = false;
        
        while let Some(c) = self.current() {
            if c.is_numeric() {
                num.push(c);
                self.advance();
            } else if c == '.' && !is_float {
                // Check if next character is a digit
                if self.pos + 1 < self.input.len() && self.input[self.pos + 1].is_numeric() {
                    is_float = true;
                    num.push(c);
                    self.advance();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        
        if is_float {
            Token::FloatLiteral(num.parse().unwrap())
        } else {
            Token::IntLiteral(num.parse().unwrap())
        }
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

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();

        match self.current() {
            None => Token::Eof,
            Some('"') => Token::StringLiteral(self.read_string()),
            Some(c) if c.is_numeric() => self.read_number(),
            Some(c) if c.is_alphabetic() => {
                let id = self.read_identifier();
                match id.as_str() {
                    "print" => Token::Print,
                    "let" => Token::Let,
                    "const" => Token::Const,
                    "while" => Token::While,
                    "for" => Token::For,
                    "to" => Token::To,
                    "if" => Token::If,
                    "else" => Token::Else,
                    "as" => Token::As,
                    "int" => Token::TypeInt,
                    "float" => Token::TypeFloat,
                    "bool" => Token::TypeBool,
                    "string" => Token::TypeString,
                    "true" => Token::True,
                    "false" => Token::False,
                    _ => Token::Identifier(id),
                }
            }
            Some('=') => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::EqualEqual
                } else {
                    Token::Equal
                }
            }
            Some('!') => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::NotEqual
                } else {
                    Token::Not
                }
            }
            Some('&') => {
                self.advance();
                if self.current() == Some('&') {
                    self.advance();
                    Token::And
                } else {
                    panic!("Unexpected character: & (did you mean &&?)");
                }
            }
            Some('|') => {
                self.advance();
                if self.current() == Some('|') {
                    self.advance();
                    Token::Or
                } else {
                    panic!("Unexpected character: | (did you mean ||?)");
                }
            }
            Some('<') => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::LessEq
                } else {
                    Token::Less
                }
            }
            Some('>') => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::GreaterEq
                } else {
                    Token::Greater
                }
            }
            Some('+') => {
                self.advance();
                Token::Plus
            }
            Some('-') => {
                self.advance();
                Token::Minus
            }
            Some('*') => {
                self.advance();
                Token::Star
            }
            Some('/') => {
                self.advance();
                Token::Slash
            }
            Some('%') => {
                self.advance();
                Token::Percent
            }
            Some('(') => {
                self.advance();
                Token::LeftParen
            }
            Some(')') => {
                self.advance();
                Token::RightParen
            }
            Some('{') => {
                self.advance();
                Token::LeftBrace
            }
            Some('}') => {
                self.advance();
                Token::RightBrace
            }
            Some(':') => {
                self.advance();
                Token::Colon
            }
            Some(';') => {
                self.advance();
                Token::Semicolon
            }
            Some(c) => panic!("Unexpected character: {}", c),
        }
    }
}
