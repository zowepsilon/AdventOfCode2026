use std::{fs, path::PathBuf};

mod lex;
mod compile;
mod interpret;

fn resolve_includes(mut source_path: PathBuf) -> String {
    let source = match fs::read_to_string(&source_path) {
        Ok(source) => source,
        Err(e) => panic!("ERROR while reading `{}`: {e:?}", source_path.display())
    };
    source_path.pop();
    let dir = source_path;
    let mut included_source = String::new();

    for line in source.lines() {
        if line.starts_with("#include ") {
            let include = PathBuf::from(&line[9..]);
            let Ok(include) = std::fs::canonicalize(dir.join(&include))
                else { panic!("no such file or directory: {}", include.display()) };

            included_source.push_str(&resolve_includes(include));
        } else {
            included_source.push_str(line);
            included_source.push('\n');
        }
    }

    included_source
}

fn main() {
    let mut args = std::env::args();
    let myself = args.next().unwrap();
    let Some(program) = args.next()
        else { panic!("Usage: {myself} program.aoc") };
    let action = args.next();

    let source = resolve_includes(program.into());
    let tokens = lex::lex(&source);
    if action.as_deref() == Some("--lex") {
        for tok in &tokens {
            println!("{tok}");
        }
        return;
    }
    let mut instructions = vec![];
    let mut tokens = tokens.into_iter().peekable();
    while tokens.peek().is_some() {
        compile::expression(&mut tokens, &mut instructions);
    }

    if action.as_deref() == Some("--compile") {
        for instr in &instructions {
            eprintln!("{instr:?}");
        }
        return;
    }
    
    let debug = action.as_deref() == Some("--debug");
    let mut state = interpret::Interpreter::new(debug);
    for instr in &instructions {
        state.run(instr);
    }
}