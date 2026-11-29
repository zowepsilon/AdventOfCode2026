use std::{collections::{HashMap, hash_map::Entry}, fmt::Display, rc::Rc};

use crate::compile::Instruction;

mod lex;
mod compile;

#[derive(Clone, Debug)]
enum Value {
    Null,
    Int(i64),
    Array(Vec<Value>),
    Str(smol_str::SmolStr),
    Quote(Rc<[Instruction]>),
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int(l0), Self::Int(r0)) => l0 == r0,
            (Self::Array(l0), Self::Array(r0)) => l0 == r0,
            (Self::Str(l0), Self::Str(r0)) => l0 == r0,
            (Self::Quote(_), Self::Quote(_)) => panic!("cannot compare quotes"), // OCaml reference
            (Self::Null, Self::Null) => true,
            _ => false,
        }
    }
}

macro_rules! extract_typed {
    ($fn_name:ident -> $ret:ty, $name:literal, $pat:pat => $e:expr) => {
        fn $fn_name(self) -> $ret {
            use Value::*;
            match self {
                $pat => $e,
                _ => panic!("type error: {self} is not {}", $name)
            }
        }
    };
}

#[allow(unused)]
impl Value {
    extract_typed!(null -> (), "null", Null => ());
    extract_typed!(int -> i64, "an int", Int(i) => i);
    extract_typed!(array -> Vec<Value>, "an array", Array(a) => a);
    extract_typed!(str -> smol_str::SmolStr, "a string", Str(s) => s);
    extract_typed!(quote -> Rc<[Instruction]>, "a quote", Quote(q) => q);

    fn boolish(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Int(i) => *i != 0,
            Value::Array(values) => !values.is_empty(),
            Value::Str(str) => !str.is_empty(),
            Value::Quote(instructions) => true,
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Null => write!(f, "!"),
            Value::Int(i) => write!(f, "{i}"),
            Value::Array(arr) => write!(f, "{{{}}}", arr.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")),
            Value::Str(contents) => write!(f, "{}", contents),
            Value::Quote(_) => write!(f, "'(...)"),
        }
    }
}

#[derive(Default)]
struct Interpreter {
    stack: Vec<Value>,
    variables: HashMap<smol_str::SmolStr, Value>,
}

impl Interpreter {
    fn run(&mut self, instr: &Instruction) {
        //eprintln!("{:?}", instr);
        //eprintln!("{:?}", self.stack);
        use Instruction as I;
        match instr {
            I::Get(var) => {
                let val =
                    match self.variables.entry(var.clone()) {
                        Entry::Vacant(_) => panic!("unknown variable {var}"),
                        Entry::Occupied(entry) => {
                            match entry.get() {
                                Value::Array(_) => entry.remove(),
                                v => v.clone()
                            }
                        },
                    };
                
                self.stack.push(val);
            },
            I::Set(var) => {
                let val = self.pop();
                self.variables.insert(var.clone(), val);
            },
            I::Null => self.push(Value::Null),
            I::ConstInt(i) => self.push(Value::Int(*i)),
            I::ConstStr(str) => self.push(Value::Str(str.clone())),
            I::Quote(instructions) => self.push(Value::Quote(instructions.clone())),
            I::ConstEmptyList => self.push(Value::Array(vec![])),
            I::Drop => {self.pop();},
            I::Dup => {
                let val = self.pop();
                self.push(val.clone());
                self.push(val);
            },
            I::Swap => {
                let val2 = self.pop();
                let val1 = self.pop();

                self.push(val2);
                self.push(val1);
            }
            I::GetStdin => todo!(),
            I::Println => println!("{}", self.pop()),
            I::Add => self.bin_op(|x, y| x+y),
            I::Sub => self.bin_op(|x, y| x-y),
            I::Mul => self.bin_op(|x, y| x*y),
            I::Div => self.bin_op(|x, y| x/y),
            I::Mod => self.bin_op(|x, y| x%y),
            I::Pow => self.bin_op(|x, y| x.pow(y as u32)),
            I::Equal => {
                let y = self.pop();
                let x = self.pop();
                self.push(Value::Int((x==y) as i64))

            }
            I::Iota => {
                let n = self.pop().int();
                let arr = (0..n).into_iter().map(Value::Int).collect();
                self.push(Value::Array(arr));
            },
            I::Split => {
                let sep = self.pop();
                let str = self.pop().str();

                let split =
                    match sep {
                        Value::Null => str.chars().map(Into::into).map(Value::Str).collect(),
                        _ => str.split(&*sep.str()).map(Into::into).map(Value::Str).collect()
                    };
                self.push(Value::Array(split))
            },
            I::Index => {
                let index = self.pop().int();
                let arr = self.pop().array();
                let val = arr[index as usize].clone();
                self.push(Value::Array(arr));
                self.push(val);
            },
            I::Map => {
                let fun = self.pop().quote();
                let arr = self.pop().array();
                let arr = arr.into_iter().map(|x| {
                    self.push(x);
                    for instr in fun.iter() {
                        self.run(instr);
                    }
                    self.pop()
                }).collect();
                
                self.push(Value::Array(arr));
            },
            I::If(then_block, else_block) => {
                let cond = self.pop().boolish();

                if cond {
                    for instr in then_block.iter() {
                        self.run(instr);
                    }
                } else if let Some(else_block) = else_block {
                    for instr in else_block.iter() {
                        self.run(instr);
                    }
                }
            },
            I::Loop(body) => {
                while self.pop().boolish() {
                    for instr in body.iter() {
                        self.run(instr);
                    }
                }
            },
        }
    }

    fn push(&mut self, val: Value) {
        self.stack.push(val);
    }

    fn pop(&mut self) -> Value {
        self.stack.pop().unwrap_or_else(|| panic!("empty stack"))
    }

    fn bin_op(&mut self, op: impl FnOnce(i64, i64) -> i64) {
        let y = self.pop().int();
        let x = self.pop().int();
        self.push(Value::Int(op(x, y)));
    }
}

fn main() {
    let mut args = std::env::args();
    let myself = args.next().unwrap();
    let Some(program) = args.next()
        else { panic!("Usage: {myself} program.aoc") };

    let tokens = lex::lex(&std::fs::read_to_string(program).unwrap());
    let mut instructions = vec![];
    let mut tokens = tokens.into_iter().peekable();
    while tokens.peek().is_some() {
        compile::expression(&mut tokens, &mut instructions);
    }

    let mut state = Interpreter::default();
    for instr in &instructions {
        state.run(instr);
    }
}