
use crate::token::{ Token, TokenType };

enum LexErrorType {
    InvalidToken(String),
    UnclosedPetik,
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
            UnclosedPetik => {
                err.push_str("Petik tidak tertutup.");
            }
        };

        err
    }
}

pub struct Lexer {
    char_ctr : usize,
    line_ctr : usize,
}

impl Lexer {
    pub fn new() -> Lexer {
        Lexer {
            char_ctr: 0, 
            line_ctr: 0,
        }
    }

    fn see(&self, text: &str) -> Option<char> {
        let ch = text.get(self.char_ctr..self.char_ctr+1)?;
        ch.chars().next()
    }

    fn peek(&self, text:&str, num: usize) -> Option<char> {
        let ch = text.get(self.char_ctr+num..self.char_ctr+num+1)?;
        ch.chars().next()
    }

    fn advance(&mut self) {
        self.char_ctr += 1;
    }

    fn identifier_or_keyword(&mut self, text: &str) -> Option<Token> {
        let mut lexeme = String::new();
        while let Some(ch) = self.see(text) && (ch.is_ascii_alphanumeric() || ch == '_') {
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
        Some(match word {
            "kalau" => TokenType::Kalau,
            "namun" => TokenType::Namun,
            "datum" => TokenType::Datum,
            "benar" => TokenType::Benar,
            "salah" => TokenType::Salah,
            "rubah" => TokenType::Rubah,
            "slagi" => TokenType::Slagi,
            "untuk" => TokenType::Untuk,
            "cetak" => TokenType::Cetak,
            "henti" => TokenType::Henti,
            "lewat" => TokenType::Lewat,
            "dalam" => TokenType::Dalam,
            "hasil" => TokenType::Hasil,
            "kerja" => TokenType::Kerja,
            "jenis" => TokenType::Jenis,
            "model" => TokenType::Model,
            "tetap" => TokenType::Tetap,
            "modul" => TokenType::Modul,
            "lihat" => TokenType::Lihat,
            "kasus" => TokenType::Kasus,
            "jatuh" => TokenType::Jatuh,

            _ => return None
        })
    }

    fn number(&mut self, text: &str) -> Option<Token> {
        let mut lexeme = String::new();
        let mut has_point = false;
        while let Some(ch) = self.see(text) {
            if ch.is_ascii_digit() {
                lexeme.push(ch);
                self.advance();
            } else if ch == '.' && !has_point  {
                has_point = true;
                lexeme.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if lexeme.len() == 0 { 
            None
        } else {
            Some(Token { line: self.line_ctr, ty: TokenType::AngkaLiteral, lexeme : lexeme })
        }

    }

    fn string(&mut self, text: &str) -> Result<Token, LexError> {
        let mut lexeme = if let Some(ch) = self.see(text) && ch == '"' {
            self.advance();
            String::from(ch)
        } else {
            return Err(LexError { 
                ty: LexErrorType::InvalidToken(String::from("Mengharapkan tanda petik (\")")), 
                line: self.line_ctr 
            })
        };

        while let Some(ch) = self.see(text) && ch != '"' {
            if ch == '\\' && let Some(esc) = self.peek(text, 1) {
                match esc {
                    '\\' => lexeme.push('\\'),
                    '"' => lexeme.push('"'),
                    'n' => lexeme.push('\n'),
                    't' => lexeme.push('\t'),
                    c @ _ => lexeme.push(c)
                }
                self.advance();
                self.advance();
            } else {
                self.advance();
                lexeme.push(ch)
            }
        }

        if let Some(ch) = self.see(text) && ch == '"' {
            self.advance();
            lexeme.push(ch);
            Ok(Token { line: self.line_ctr, ty: TokenType::PetikLiteral, lexeme })
        } else {
            Err(LexError { ty: LexErrorType::UnclosedPetik, line: self.line_ctr })
        }
    }

    fn create_basic_token(&mut self, text: &str) -> Result<Token, LexError> {
        match self.get_operator(text) {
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

    fn get_operator(&mut self, text: &str) -> Result<(TokenType, String), String> {
        let mut lexeme = if let Some(ch) = self.see(text) {
            String::from(ch)
        } else { 
            String::new()
        };

        let tt = match self.see(text).unwrap_or('_') {
            '+' => TokenType::Plus,
            '-' => TokenType::Minus,
            '*' => TokenType::Asterisk,
            '/' => TokenType::Solidus,
            '%' => TokenType::Modulus,
            '$' => TokenType::Dollar,
            '.' => TokenType::Dot,
            ',' => TokenType::Comma,
            ':' => TokenType::Colon,
            '(' => TokenType::Lparen,
            ')' => TokenType::Rparen,
            '[' => TokenType::Lsquare,
            ']' => TokenType::Rsquare,
            '{' => TokenType::Lcurly,
            '}' => TokenType::Rcurly,
            '&' => TokenType::Ampersand,
            '|' => {
                if let Some(ch) = self.peek(text, 1) && ch == '>' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::PipeLine
                } else {
                    TokenType::Pipe
                }
            },
            '!' => {
                if let Some(ch) = self.peek(text, 1) && ch == '=' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                }
            }
            '=' => {
                if let Some(ch) = self.peek(text, 1) && ch == '=' {
                    if let Some(ch) = self.peek(text, 2) && ch == '>' {
                        TokenType::Equal
                    } else {
                        self.advance();
                        lexeme.push(ch);
                        TokenType::EqualEqual
                    }
                } else if let Some(ch) = self.peek(text, 1) && ch == '>' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::Arrow
                } else {
                    TokenType::Equal
                }
            },
            '<' => {
                if let Some(ch) = self.peek(text, 1) && ch == '=' {
                    self.advance();
                    lexeme.push(ch);
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                }
            },
            '>' => {
                if let Some(ch) = self.peek(text, 1) && ch == '=' {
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

    fn single_line_comment(&mut self, text: &str) {
        while let Some(ch) = self.see(text) {
            if ch == '\n' {
                self.line_ctr += 1;
                self.char_ctr += 1;
                break
            } 
            self.char_ctr += 1;
        }
    }

    fn multi_line_comment(&mut self, text: &str) {
        self.advance(); self.advance();
        while let Some(ch) = self.see(text) && ch != '*'
            && let Some(peeked) = self.peek(text, 1) && peeked != '/' {
            if ch == '\n' {
                self.line_ctr += 1;
            }
            self.advance();
        }
        self.advance(); self.advance();
    }

    fn skip_whitespace(&mut self, text: &str) {
        while let Some(ch) = self.see(text) && ch.is_ascii_whitespace() {
            if ch == '\n' {
                self.line_ctr += 1;
            }
            self.advance();
        }
    }

    pub fn lex(self: &mut Self, text: &str) -> Result<Vec<Token>, Vec<LexError>>{
        self.char_ctr = 0;
        self.line_ctr = 1;
        let mut tokens : Vec<Token> = Vec::new();
        let mut errors : Vec<LexError> = Vec::new();

        while let Some(ch) = self.see(text) {
            let token = if ch.is_ascii_alphabetic() || ch == '_' {
                self.identifier_or_keyword(text)
            } else if ch.is_digit(10) {
                self.number(text)
            } else if ch.is_ascii_whitespace() {
                self.skip_whitespace(text);
                None
            } else if ch == '#' {
                self.single_line_comment(text);
                None
            } else if ch == '/' && let Some(peeked) = self.peek(text, 1) && peeked == '*' {
                self.multi_line_comment(text);
                None
            } else if ch == '"' {
                match self.string(text) {
                    Ok(token) => Some(token),
                    Err(e) => {
                        errors.push(e);
                        None
                    }
                }
            } else {
                match self.create_basic_token(text) {
                    Ok(token) => Some(token),
                    Err(e) => {
                        errors.push(e);
                        None
                    }
                }
            };

            match token {
                Some(tok) => tokens.push(tok),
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


