use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: n-puzzle <file>");
        process::exit(1);
    }
    match fs::read_to_string(&args[1]) {
        Ok(content) => {
            println!("The content of '{}' is:\n\n{}", args[1], content)
        }
        Err(e) => {
            eprintln!("error: cannot read '{}': {}", args[1], e);
            process::exit(1);
        }
    }
}
