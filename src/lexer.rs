
use crate::token::{ Token, TokenType };

enum LexErrorType {
    InvalidToken(String),
}

pub struct LexError {
    ty : LexErrorType,
    pub line : usize,
}

impl LexError {
    pub fn to_string(&self) -> String {
        use LexErrorType::*;
        let mut err = format!("[Baris {}] ", self.line);

        match &self.ty {
            InvalidToken(sym) => {
                err.push_str("Simbol tidak valid: ");
                err.push_str(&sym);
            },
        };

        err
    }
}

pub struct Lexer<'a> {
    char_ctr : usize,
    line_ctr : usize,
    text: Option<&'a str>
}

impl<'a> Lexer<'a> {
    pub fn new() -> Lexer<'a> {
        Lexer {
            char_ctr: 0, 
            line_ctr: 0,
            text: None
        }
    }

    fn see(&self) -> Option<char> {
        let text = self.text?;
        let ch = text.get(self.char_ctr..self.char_ctr+1)?;
        ch.chars().next()
    }

    fn peek(&self) -> Option<char> {
        let text = self.text?;
        let ch = text.get(self.char_ctr+1..self.char_ctr+2)?;
        ch.chars().next()
    }

    fn advance(&mut self) {
        self.char_ctr += 1;
    }

    fn identifier_or_keyword(&mut self) -> Option<Token> {
        let mut lexeme = String::new();
        while let Some(ch) = self.see() && ch.is_ascii_alphanumeric() {
            lexeme.push(ch);
            self.advance();
        }

        if lexeme.len() == 0 { 
            None
        } else if let Some(ty) = self.get_keyword_type(&lexeme) {
            Some(Token { line: self.line_ctr, ty, lexeme})
        } else {
            Some(Token { line: self.line_ctr, ty: TokenType::Identifier, lexeme })
        }
    }

    fn get_keyword_type(&self, word: &str) -> Option<TokenType> {
        match word {
            "kalau" => Some(TokenType::Kalau),
            "namun" => Some(TokenType::Namun),
            "datum" => Some(TokenType::Datum),
            _ => None
        }
    }

    fn number(&mut self) -> Option<Token> {
        let mut lexeme = String::new();
        while let Some(ch) = self.see() && ch.is_ascii_digit() {
            lexeme.push(ch);
            self.advance();
        }

        if lexeme.len() == 0 { 
            None
        } else {
            Some(Token { line: self.line_ctr, ty: TokenType::Number, lexeme : lexeme })
        }

    }

    fn create_basic_token(&mut self) -> Result<Token, LexError> {
        match self.get_operator() {
            Ok(op) => Ok(Token {
                ty: op.0,
                line: self.line_ctr,
                lexeme: op.1
            }),
            Err(lexeme) => Err(LexError { 
                ty: LexErrorType::InvalidToken(lexeme), 
                line: self.line_ctr, 
            })
        }
    }

    fn get_operator(&mut self) -> Result<(TokenType, String), String> {
        let mut lexeme = if let Some(ch) = self.see() {
            String::from(ch)
        } else { 
            String::new()
        };

        let tt = match self.see().unwrap_or('_') {
            '+' => TokenType::Plus,
            '-' => TokenType::Minus,
            '*' => TokenType::Asterisk,
            '/' => TokenType::Solidus,
            '%' => TokenType::Modulus,
            '=' => {
                if let Some(ch) = self.peek() && ch == '=' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                }
            },
            '<' => {
                if let Some(ch) = self.peek() && ch == '=' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                }
            },
            '>' => {
                if let Some(ch) = self.peek() && ch == '=' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                }
            },
            _ => {
                // early return advancing the bad lexeme
                self.advance();
                return Err(lexeme) 
            }
        };

        self.advance();

        Ok((tt, lexeme))
    }

    fn single_line_comment(&mut self) {
        while let Some(ch) = self.see() {
            if ch == '\n' {
                self.line_ctr += 1;
                self.char_ctr += 1;
                break
            } 
            self.char_ctr += 1;
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.see() && ch.is_ascii_whitespace() {
            if ch == '\n' {
                self.line_ctr += 1;
            }
            self.advance();
        }
    }

    pub fn lex(self: &mut Self, text: &'a str) -> Result<Vec<Token>, Vec<LexError>>{
        self.text = Some(text);
        self.char_ctr = 0;
        self.line_ctr = 1;
        let mut tokens : Vec<Token> = Vec::new();
        let mut errors : Vec<LexError> = Vec::new();

        while let Some(ch) = self.see() {
            let token = if ch.is_ascii_alphabetic() {
                self.identifier_or_keyword()
            } else if ch.is_digit(10) {
                self.number()
            } else if ch.is_ascii_whitespace() {
                self.skip_whitespace();
                None
            } else if ch == '#' {
                self.single_line_comment();
                None
            } else {
                match self.create_basic_token() {
                    Ok(token) => Some(token),
                    Err(e) => {
                        errors.push(e);
                        None
                    }
                }
            };

            match token {
                Some(tok) => { tokens.push(tok); },
                None => ()
            };
        }

        if errors.len() > 0 {
            Err(errors)
        } else {
            Ok(tokens)
        }
    }
}


