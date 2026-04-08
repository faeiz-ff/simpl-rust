
mod lexer;
mod token;
use std::io::{self, Write};

use crate::lexer::Lexer;

fn main() -> io::Result<()> {
    
    loop {
        print!(">> ");
        io::stdout().flush()?;

        let mut lexr = Lexer::new();
        let mut buff = String::new();
    
        io::stdin().read_line(&mut buff)?;

        if buff.trim() == "Quit" {
            break;
        }

        match lexr.lex(&buff) {
            Ok(tokens) => for tok in tokens {
                println!("Token {} {} {:?}", tok.line, tok.lexeme, tok.ty);
            },
            Err(errs) => for err in errs {
                println!("{}", err.to_string());
            }
        }
    };

    Ok(())
}
