use std::{iter::Peekable, rc::Rc};
use crate::{compile::Instruction::Quote, lex::Token};

#[derive(Debug, Clone)]
pub enum Instruction {
    Get(smol_str::SmolStr),
    Set(smol_str::SmolStr),
    Null,
    ConstInt(i64),
    ConstStr(smol_str::SmolStr),
    Quote(Rc<[Instruction]>),
    ConstEmptyList,
    GetStdin,
    Println,
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
    Equal,
    Split,
    Index,
    Map,
    Iota,
    Drop,
    Dup,
    Swap,
    If(Rc<[Instruction]>, Option<Rc<[Instruction]>>),
    Loop(Rc<[Instruction]>),
}

fn identifier(id: String) -> Instruction {
    use Instruction as I;
    match &*id {
        "!" => I::Null,
        "+" => I::Add,
        "-" => I::Sub,
        "*" => I::Mul,
        "÷" => I::Div,
        "%" => I::Mod,
        "=" => I::Equal,
        "^" => I::Pow,
        "🗣️" => I::Println,
        "👀" => I::GetStdin,
        "∅" => I::ConstEmptyList,
        "🔪" => I::Split,
        "@" => I::Index,
        "|" => I::Map,
        "ι" => I::Iota,
        "🕳️" => I::Drop,
        "💏" => I::Dup,
        "↔️" => I::Swap,
        _ => I::Get(id.into())
    }
}

pub fn expression(tokens: &mut Peekable<impl Iterator<Item=Token>>, out: &mut Vec<Instruction>) {
    use crate::lex::Token::*;
    use Instruction as I;
    match tokens.next() {
        Some(Str(s)) => out.push(I::ConstStr(s.into())),
        Some(Int(i)) => out.push(I::ConstInt(i)),
        Some(LParen) => {
            let mut inside = vec![];
            while let Some(tok) = tokens.peek() && *tok != RParen {
                expression(tokens, &mut inside);
            }
            match tokens.next() {
                Some(RParen) => (),
                _ => panic!("syntax error: expected {}", RParen)
            }
            out.extend(inside);
        },
        Some(LBrack) => {
            let mut blocks = vec![];
            while let Some(tok) = tokens.peek() && *tok != RBrack {
                let mut block: Vec<I> = vec![];
                expression(tokens, &mut block);
                blocks.push(block);
            }
            match tokens.next() {
                Some(RBrack) => (),
                _ => panic!("syntax error: expected {}", RBrack)
            }

            let mut blocks = blocks.into_iter();
            let len = blocks.len();
            if len == 2 {
                let (op, arg) = (blocks.next().unwrap(), blocks.next().unwrap());
                out.extend(arg);
                out.extend(op);
                return;
            }

            let Some(first_arg) = blocks.next()
                else { panic!("syntax error: empty []") };
            out.extend(first_arg);
            
            while let Some(op) = blocks.next() {
                let Some(arg) = blocks.next()
                    else { panic!("syntax error: [] block has an even ({len}) number of instructions (last op: {op:?})") };

                out.extend(arg);
                out.extend(op);
            }
        },
        Some(Ident(id)) =>
            match &*id {
                "'" => {
                    let mut quoted = vec![];
                    expression(tokens, &mut quoted);
                    out.push(Quote(quoted.into()));
                },
                "→" => {
                    let Some(Token::Ident(var)) = tokens.next()
                        else { panic!("syntax error: an identifier must be present after →") };

                    if matches!(identifier(var.clone()), I::Get(_)) && !["'", "🔄", "→", "?"].contains(&&*var) {
                        out.push(I::Set(var.into()));
                    } else {
                        panic!("invalid name `{var}` for assignment");
                    }
                    
                },
                "?" => {
                    let mut then_block = vec![];
                    expression(tokens, &mut then_block);
                    match tokens.peek() {
                        Some(Token::Ident(c)) if *c == ":" => {
                            tokens.next();
                            let mut else_block = vec![];
                            expression(tokens, &mut else_block);

                            out.push(I::If(then_block.into(), Some(else_block.into())));
                        },
                        _ => out.push(I::If(then_block.into(), None)),
                    }
                },
                "🔄" => {
                    let mut block = vec![];
                    expression(tokens, &mut block);
                    out.push(I::Loop(block.into()));
                }
                _ => out.push(identifier(id)),
            } 
        Some(other @ (RParen | RBrack)) => panic!("syntax error: unexpected {other}"),
        Some(LBrace | RBrace) => panic!("{{}} are not supported yet"),
        None => panic!("syntax error: unexpected end of file")
    }
}