
#[derive(Debug)]
pub enum TokenType {
    Identifier,
    AngkaLiteral,
    PetikLiteral,
    Benar,
    Salah,

    Plus,
    Minus,
    Solidus,
    Asterisk,
    Modulus,

    Equal,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    Pipe,
    Ampersand,
    Bang,

    PipeLine,
    Dot,
    Comma,
    Colon,
    Lparen,
    Rparen,
    Lsquare,
    Rsquare,
    Lcurly,
    Rcurly,

    Arrow,
    Dollar,

    Kalau, Namun, Datum, Slagi, Untuk,
    Cetak, Henti, Lewat, Dalam, Hasil,
    Kerja, Jenis, Model, Tetap, Modul,
    Lihat, Kasus, Jatuh, Rubah,
}

pub struct Token {
    pub line : usize,
    pub ty : TokenType,
    pub lexeme : String
}

