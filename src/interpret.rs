use std::{cell::RefCell, collections::{HashMap, hash_map::Entry}, fmt::Display, io::{self, Read}, ops::Deref, rc::Rc};

use crate::compile::Instruction;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Int(i64),
    Array(Rc<RefCell<Vec<Value>>>),
    Dict(Rc<RefCell<HashMap<Value, Value>>>),
    Str(smol_str::SmolStr),
    Quote(Rc<[Instruction]>),
}

impl Eq for Value {}

impl std::hash::Hash for Value {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);

        match self {
            Value::Null => (),
            Value::Int(i) => i.hash(state),
            Value::Array(arr) => arr.borrow().iter().for_each(|x| x.hash(state)),
            Value::Dict(dict) => dict.borrow().iter().for_each(|(k,v)| {
                k.hash(state);
                v.hash(state);
            }),
            Value::Str(str) => str.hash(state),
            Value::Quote(instructions) => (instructions.deref() as *const _ as *const () as usize).hash(state),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int(l0), Self::Int(r0)) => l0 == r0,
            (Self::Array(l0), Self::Array(r0)) => l0 == r0,
            (Self::Str(l0), Self::Str(r0)) => l0 == r0,
            (Self::Quote(_), Self::Quote(_)) => panic!("cannot compare quotes"), // OCaml reference!!!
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
    extract_typed!(array -> Rc<RefCell<Vec<Value>>>, "an array", Array(a) => a);
    extract_typed!(dict -> Rc<RefCell<HashMap<Value, Value>>>, "a dict", Dict(a) => a);
    extract_typed!(str -> smol_str::SmolStr, "a string", Str(s) => s);
    extract_typed!(quote -> Rc<[Instruction]>, "a quote", Quote(q) => q);

    fn new_array(arr: Vec<Value>) -> Self {
        Value::Array(Rc::new(RefCell::new(arr)))
    }

    fn boolish(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Int(i) => *i != 0,
            Value::Array(values) => !values.borrow().is_empty(),
            Value::Dict(values) => !values.borrow().is_empty(),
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
            Value::Array(arr) =>
                if arr.borrow().len() >= 1000 {
                    write!(f, "{{{}, ...}}", arr.borrow().iter().take(1000).map(ToString::to_string).collect::<Vec<_>>().join(", "))
                } else {
                    write!(f, "{{{}}}", arr.borrow().iter().map(ToString::to_string).collect::<Vec<_>>().join(", "))
                },
            Value::Dict(dict) =>
                if dict.borrow().len() >= 1000 {
                    write!(f, "{{{}, ...}}", dict.borrow().iter().take(1000).map(|(k, v)| format!("{k} => {v}")).collect::<Vec<_>>().join(", "))
                } else {
                    write!(f, "{{{}}}", dict.borrow().iter().map(|(k, v)| format!("{k} => {v}")).collect::<Vec<_>>().join(", "))
                },
            
            Value::Str(contents) => write!(f, "{}", contents),
            Value::Quote(_) => write!(f, "'(...)"),
        }
    }
}

#[derive(Default)]
pub struct Interpreter {
    pub stack: Vec<Value>,
    pub variables: HashMap<smol_str::SmolStr, Value>,
    pub functions: HashMap<smol_str::SmolStr, Rc<[Instruction]>>,
    pub debug: bool,
}

impl Interpreter {
    pub fn new(debug: bool) -> Self {
        Self {
            variables: HashMap::new(),
            debug,
            ..Default::default()
        }
    }

    pub fn run(&mut self, instr: &Instruction) {
        if self.debug {
            eprintln!("{:?}", instr);
            eprintln!("{:?}", self.stack);
        }
        use Instruction as I;
        match instr {
            I::Get(var) => {
                match self.variables.entry(var.clone()) {
                    Entry::Vacant(_) =>
                        match self.functions.get(var) {
                            Some(fun) => {
                                let fun = Rc::clone(fun);
                                for instr in &*fun {
                                    self.run(instr);
                                }
                            },
                            None => panic!("unknown variable or function `{var}`")
                        },
                    Entry::Occupied(entry) => {
                        let val = entry.get().clone();
                        self.push(val);

                    },
                };
                
            },
            I::Set(var) => {
                let val = self.pop();
                self.variables.insert(var.clone(), val);
            },
            I::Replace(var) => {
                let val = self.pop();
                let old = self.variables.insert(var.clone(), val.clone());
                self.push(old.unwrap_or(val));
            },
            I::Null => self.push(Value::Null),
            I::ConstInt(i) => self.push(Value::Int(*i)),
            I::ConstStr(str) => self.push(Value::Str(str.clone())),
            I::Quote(instructions) => self.push(Value::Quote(instructions.clone())),
            I::ConstEmptyList => self.push(Value::Array(Rc::new(RefCell::new(vec![])))),
            I::ConstEmptyDict => self.push(Value::Dict(Rc::new(RefCell::new(HashMap::new())))),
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
            I::Input => {
                let mut input = String::new();
                io::stdin().read_line(&mut input).expect("failed to read stdin");
                let input = input.trim_end_matches('\n');

                self.push(Value::Str(input.into()))
            },
            I::GetStdin => {
                let mut input = String::new();
                io::stdin().read_to_string(&mut input).expect("failed to read stdin");
                
                self.push(Value::Str(input.into()))
                
            }
            I::Print => print!("{}", self.pop()),
            I::Add => self.bin_op(|x, y| x+y),
            I::Sub => self.bin_op(|x, y| x-y),
            I::Mul => self.bin_op(|x, y| x*y),
            I::Div => self.bin_op(|x, y| x/y),
            I::Mod => self.bin_op(|x, y| x%y),
            I::Pow => self.bin_op(|x, y| x.pow(y as u32)),
            I::Le => self.bin_op(|x, y| (x <= y) as i64),
            I::Lt => self.bin_op(|x, y| (x < y) as i64),
            I::Ge => self.bin_op(|x, y| (x >= y) as i64),
            I::Gt => self.bin_op(|x, y| (x > y) as i64),
            I::Equal => {
                let y = self.pop();
                let x = self.pop();
                self.push(Value::Int((x==y) as i64))

            }
            I::Iota => {
                let n = self.pop().int();
                let arr = (0..n).into_iter().map(Value::Int).collect();
                self.push(Value::new_array(arr));
            },
            I::Split => {
                let sep = self.pop();
                let str = self.pop().str();

                let split =
                    match sep {
                        Value::Null => str.chars().map(Into::into).map(Value::Str).collect(),
                        _ => str.split(&*sep.str()).map(Into::into).map(Value::Str).collect()
                    };
                self.push(Value::new_array(split))
            },
            I::Index => {
                let index = self.pop();
                let val = match self.pop() {
                    v @ Value::Array(_) => {
                        let arr = v.array();
                        arr.borrow()[index.int() as usize].clone()
                    },
                    v @ Value::Dict(_) => {
                        let dict = v.dict();
                        
                        (*dict.borrow()).get(&index).cloned().unwrap_or(Value::Null)
                    },
                    _ => panic!("expected array or dict for indexing")
                };
                
                self.push(val);
            },
            I::IndexSet => {
                let val = self.pop();
                let index = self.pop();
                match self.pop() {
                    Value::Array(arr) => {
                        let mut arr_handle = arr.borrow_mut();
                        let index = index.int();
                        let Some(place) = arr_handle.get_mut(index as usize)
                            else { panic!("invalid index {index} for {}", Value::Array(arr.clone())) };
                        *place = val;
                    },
                    Value::Dict(dict) => {
                        dict.borrow_mut().insert(index, val);
                    },
                    _ => panic!("expected array or dict for mut indexing"),
                }                
            },
            I::Push => {
                let elmt = self.pop();
                let arr = self.pop().array();

                arr.borrow_mut().push(elmt);
                self.push(Value::Array(arr));
            },
            I::Pop => {
                let arr = self.pop().array();
                let Some(elmt) = arr.borrow_mut().pop()
                    else { panic!("tried to pop an empty array") };

                self.push(Value::Array(arr));
                self.push(elmt);
            },
            I::RunQuote => {
                let quote = self.pop().quote();
                for instr in &*quote {
                    self.run(instr);
                }
            },
            I::ToInt => {
                let x = self.pop().str();
                let Ok(x) = x.parse()
                    else { panic!("could not convert {x} to an int") };

                self.push(Value::Int(x));
            },
            I::ToString => {
                let x = self.pop();
                self.push(Value::Str(smol_str::format_smolstr!("{x}")));
            },
            I::Debug => {
                eprintln!("[{}]", self.stack.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(", "));
            }
            I::Map => {
                let fun = self.pop().quote();
                let arr = self.pop().array();
                let arr = arr.borrow().iter().map(|x| {
                    self.push(x.clone());
                    for instr in fun.iter() {
                        self.run(instr);
                    }
                    self.pop()
                }).collect();
                
                self.push(Value::new_array(arr));
            },
            I::Fold => {
                let fun = self.pop().quote();
                let arr = self.pop().array();
                for x in &*arr.borrow() {
                    self.push(x.clone());
                    for instr in fun.iter() {
                        self.run(instr);
                    }
                }                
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
            I::Loop(cond, body) => {
                loop {
                    for instr in cond.iter() {
                        self.run(instr);
                    }
                    if !self.pop().boolish() { break; }
                    for instr in body.iter() {
                        self.run(instr);
                    }
                }
            },
            I::Fn(name, body) => {
                self.functions.insert(name.clone(), Rc::clone(body));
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