
#[derive(Debug)]
pub enum TokenType {
    Identifier,
    Number,

    Plus,
    Minus,
    Solidus,
    Asterisk,
    Modulus,

    Equal,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    Kalau, Namun, Datum
}

pub struct Token {
    pub line : usize,
    pub ty : TokenType,
    pub lexeme : String
}

