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
        eprintln!("\nExample program:");
        eprintln!("let x = 10;");
        eprintln!("if x > 5 {{");
        eprintln!("    print \"x is big\";");
        eprintln!("}} else {{");
        eprintln!("    print \"x is small\";");
        eprintln!("}}");
        eprintln!("\nOther examples:");
        eprintln!("let y = 5 * 3;");
        eprintln!("print y;");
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
