use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Str(String),
    Ident(String),
    Int(i64),
    LParen,
    RParen,
    LBrack,
    RBrack,
    LBrace,
    RBrace,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Ident(s) => write!(f, "{s}"),
            Token::Int(i) => write!(f, "{i}"),
            Token::Str(s) => write!(f, "\"{s}\""),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBrack => write!(f, "["),
            Token::RBrack => write!(f, "]"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
        }
    }
}

fn is_explicit(c: &str) -> bool {
    c.chars().next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn lex(program: &str) -> Vec<Token> {
    use Token::*;
    let mut tokens = vec![];
    let mut chars = program.graphemes(true).peekable();

    while let Some(c) = chars.peek() {
        match *c {
        | " " | "\n" | "\t" | "\r\n" => { chars.next(); },
        | "(" => { chars.next(); tokens.push(LParen); },
        | ")" => { chars.next(); tokens.push(RParen); },
        | "[" => { chars.next(); tokens.push(LBrack); },
        | "]" => { chars.next(); tokens.push(RBrack); },
        | "{" => { chars.next(); tokens.push(LBrace); },
        | "}" => { chars.next(); tokens.push(RBrace); },
        | "⊦" => loop {match chars.next() {
            Some("\n") => break,
            _ => ()
        }},
        | "\"" => {
            chars.next();
            let mut contents = String::new();
            loop {
                let Some(c) = chars.next() else { panic!("unterminated string literal") };
                match c {
                | "\"" => break,
                | "\\" => {
                    match chars.next() {
                        None => contents.push_str(c),
                        Some("n") => contents.push('\n'),
                        Some("\"") => contents.push('\"'),
                        Some("t") => contents.push('\t'),
                        Some("\\") => contents.push('\\'),
                        Some(c2) => { contents.push_str(c); contents.push_str(c2); }
                    }
                },
                _ => contents.push_str(c),
                }
            }
            tokens.push(Str(contents));
        },
        | c if c.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
            let mut num = String::new();
            while let Some(c) = chars.peek().copied() && c.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                chars.next();
                if c != "_" {
                    num.push_str(c);
                }
            }
            tokens.push(Token::Int(num.parse().unwrap()))
        },
        | c if is_explicit(c) => {
                let mut name = String::new();
                while let Some(c) = chars.peek().copied() && is_explicit(c) {
                    chars.next();
                    name.push_str(c);
                }
                tokens.push(Ident(name));
            },
        | _ => tokens.push(Ident(chars.next().unwrap().into())),
        }
    }

    tokens
}