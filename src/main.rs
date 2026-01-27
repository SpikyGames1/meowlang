mod ast;
mod lexer;
mod parser;
mod codegen;

use lexer::Lexer;
use parser::Parser;
use codegen::CodeGen;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <input.txt>", args[0]);
        eprintln!("\nExample program with type system:");
        eprintln!("let x: int = 10;");
        eprintln!("let y: float = 3.14;");
        eprintln!("let is_big: bool = x > 5;");
        eprintln!("if is_big {{");
        eprintln!("    print \"x is big\";");
        eprintln!("    print x;");
        eprintln!("}} else {{");
        eprintln!("    print \"x is small\";");
        eprintln!("}}");
        eprintln!("\nType features:");
        eprintln!("- Types: int, float, bool, string");
        eprintln!("- Type inference: let z = 42;");
        eprintln!("- Type casting: let f = x as float;");
        eprintln!("- Boolean literals: true, false");
        eprintln!("- Operators: +, -, *, /, %, <, >, <=, >=, ==, !=, &&, ||, !");
        std::process::exit(1);
    }
    
    let source = std::fs::read_to_string(&args[1])
        .expect("Failed to read input file");
    
    let lexer = Lexer::new(&source);
    let mut parser = Parser::new(lexer);
    let ast = parser.parse();
    
    let mut codegen = CodeGen::new();
    let asm = codegen.compile(ast);
    
    print!("{}", asm);
}
