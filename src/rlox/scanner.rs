use std::str::FromStr;

use crate::rlox::token;

use super::token::{Literal, Token, TokenType};

pub(super) struct Scanner {
    source: String,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: i32,
}

impl Scanner {
    fn default() -> Self {
        Self {
            source: String::from(""),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }
    fn scan_tokens(&mut self) -> &Vec<Token> {
        if (self.is_at_end() == true) {
            self.start = self.current;
        }

        let end_of_file = Token {
            kind: TokenType::Eof,
            lexem: String::from(""),
            line: self.line,
            literal: Literal::None,
        };
        self.tokens.push(end_of_file);

        &self.tokens
    }

    fn is_at_end(&self) -> bool {
        self.current >= (self.source.len())
    }

    fn scan_token(&mut self) {
        let c = self.advance();

        match c {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            ',' => self.add_token(TokenType::Comma),
            '.' => self.add_token(TokenType::Dot),
            '-' => self.add_token(TokenType::Minus),
            '+' => self.add_token(TokenType::Plus),
            ';' => self.add_token(TokenType::Semicolon),
            '*' => self.add_token(TokenType::Star),
            '!' => {
                let token_type = if self.match_next('=') {
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                };

                self.add_token(token_type);
            }
            '=' => {
                let token_type = if self.match_next('=') {
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                };

                self.add_token(token_type);
            }
            '<' => {
                let token_type = if self.match_next('=') {
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                };

                self.add_token(token_type);
            }
            '>' => {
                let token_type = if self.match_next('=') {
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                };

                self.add_token(token_type);
            }
            '/' => {
                if self.match_next('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(TokenType::Slash);
                }
            }
            ' ' | '\r' | '\t' => {}
            '\n' => {
                self.line += 1;
            }
            '"' => {
                self.string();
            }

            'o' => {
                if self.peek() == 'r' {
                    self.add_token(TokenType::Or);
                }
            }
            _ => {
                if self.is_digit(c) {
                    self.number();
                } else if self.is_alpha(c) {
                    self.identifier();
                } else {
                    panic!("Uknown Identifier");
                }
            }
        }
    }

    fn string(&mut self) {
        while (self.peek() != '"' && !self.is_at_end()) {
            if (self.peek() == '\n') {
                self.line += 1;
            }

            self.advance();
        }

        if (self.is_at_end()) {
            panic!("Unterminated string");
            return;
        }

        self.advance();

        let value = self.source.get(self.start + 1..self.current - 1).unwrap();

        self.add_token_with_literal(TokenType::String, Literal::String(value.to_string()));
    }

    fn number(&mut self) {
        let peek = self.peek();
        let peek_next = self.peek_next();
        while (self.is_digit(peek)) {
            self.advance();
        }

        if (peek == '.' && self.is_digit(peek_next)) {
            // consume the .
            self.advance();

            // continue consuming the decimal part
            while (self.is_digit(peek)) {
                self.advance();
            }
        }

        let parsed: f64 = self
            .source
            .get(self.start..self.current)
            .unwrap()
            .parse()
            .unwrap();

        self.add_token_with_literal(TokenType::Number, Literal::Number(parsed));
    }

    fn identifier(&mut self) {
        let peek = self.peek();
        if self.is_alphanumeric(peek) {
            self.advance();
        }

        let text = self.source.get(self.start..self.current).unwrap();

        let token_type = Self::lookup_keyword(text);

        self.add_token(token_type);
    }

    fn advance(&mut self) -> char {
        self.current += 1;

        if let Some(c) = self.source.chars().nth((self.current - 1) as usize) {
            return c;
        } else {
            panic!("WTF are you trying to do; Cant advance no more:(");
        }
    }

    fn add_token(&mut self, kind: TokenType) {
        self.add_token_with_literal(kind, Literal::None);
    }
    fn add_token_with_literal(&mut self, kind: TokenType, literal: Literal) {
        let new_token = Token {
            kind,
            literal,
            line: self.line,
            lexem: self.source[self.start..self.current].to_string(),
        };

        self.tokens.push(new_token);
    }

    fn match_next(&mut self, expected: char) -> bool {
        if (self.is_at_end() == true) {
            return false;
        } else {
            if let Some(c) = self.source.chars().nth(self.current) {
                if (c == expected) {
                    self.current += 1;
                    true
                } else {
                    false
                }
            } else {
                false
            }
        }
    }
    fn peek(&mut self) -> char {
        self.source.chars().nth(self.current).unwrap_or('\0')
    }

    fn peek_next(&mut self) -> char {
        self.source.chars().nth(self.current + 1).unwrap_or('\0')
    }

    fn is_digit(&mut self, c: char) -> bool {
        return c > '0' && c < '9';
    }

    fn is_alpha(&mut self, c: char) -> bool {
        return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c == '_');
    }

    fn is_alphanumeric(&mut self, c: char) -> bool {
        self.is_digit(c) || self.is_alpha(c)
    }

    fn lookup_keyword(identifier: &str) -> TokenType {
        match identifier {
            "and" => TokenType::And,
            "class" => TokenType::Class,
            "else" => TokenType::Else,
            "false" => TokenType::False,
            "for" => TokenType::For,
            "fun" => TokenType::Fun,
            "if" => TokenType::If,
            "nil" => TokenType::Nil,
            "or" => TokenType::Or,
            "print" => TokenType::Print,
            "return" => TokenType::Return,
            "super" => TokenType::Super,
            "this" => TokenType::This,
            "true" => TokenType::True,
            "var" => TokenType::Var,
            "while" => TokenType::While,
            _ => TokenType::Identifier,
        }
    }
}
