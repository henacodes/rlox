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
        return self.current >= (self.source.len());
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
                let token_type = if (self.match_next('=')) {
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                };

                self.add_token(token_type);
            }
            '=' => {
                let token_type = if (self.match_next('=')) {
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                };

                self.add_token(token_type);
            }
            '<' => {
                let token_type = if (self.match_next('=')) {
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                };

                self.add_token(token_type);
            }
            '>' => {
                let token_type = if (self.match_next('=')) {
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                };

                self.add_token(token_type);
            }
            '/' => {
                if self.match_next('/') {
                    while (self.peek() != '\n' && self.is_at_end() != true) {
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

            _ => panic!("Unexpected token: {c} at line"),
        }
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
        if self.is_at_end() {
            return '\0';
        }
        self.source.chars().nth(self.current).unwrap_or('\0')
    }
}
