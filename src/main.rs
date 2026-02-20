use std::env;
use std::fs::File;
use std::io::{Read, Write};
use sexp::*;
use sexp::Atom::*;

#[derive(Debug, PartialEq)]
enum Expr {
    Num(i32),
    Add1(Box<Expr>),
    Sub1(Box<Expr>),
    Negate(Box<Expr>),

}




fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => Expr::Num(i32::try_from(*n).unwrap()),
        Sexp::List(vec) => {
            match &vec[..] {
                [Sexp::Atom(S(op)), e] if op == "add1" => Expr::Add1(Box::new(parse_expr(e))),
                [Sexp::Atom(S(op)), e] if op == "sub1" => Expr::Sub1(Box::new(parse_expr(e))),
                [Sexp::Atom(S(op)), e] if op == "negate" => Expr::Negate(Box::new(parse_expr(e))),
                _ => panic!("parse error: unexpected s-expression structure"),
            }
        },
        _ => panic!("parse error: unexpected s-expression type"),
    }
}


fn compile_expr(e: &Expr) -> String {
    match e {
        Expr::Num(n) => format!("mov rax, {}", *n),
        Expr::Add1(subexpr) => compile_expr(subexpr) + "\nadd rax, 1",
        Expr::Sub1(subexpr) => compile_expr(subexpr) + "\nsub rax, 1",
        Expr::Negate(subexpr) => compile_expr(subexpr) + "\nneg rax",
    }
}



fn main() -> std::io::Result<()> {
    
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input-file> <output-file>", args[0]);
        std::process::exit(1);
    }

    let in_name = &args[1];
    let out_name = &args[2];

  
    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    
    let expr = parse_expr(&parse(&in_contents).unwrap());
    let result = compile_expr(&expr);

    let asm_program = format!("
section .text
global our_code_starts_here
our_code_starts_here:
  {}
  ret
", result);

   
    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;


  fn eval(e: &Expr) -> i32 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add1(e1) => eval(e1) + 1,
        Expr::Sub1(e1) => eval(e1) - 1,
        Expr::Negate(e1) => -eval(e1),
    }
}


    #[test]
    fn test_parse_add1() {
        let s = parse("(add1 73)").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(expr, Expr::Add1(Box::new(Expr::Num(73))));
    }

    #[test]
    fn test_parse_sub1() {
        let s = parse("(sub1 73)").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(expr, Expr::Sub1(Box::new(Expr::Num(73))));
    }

    #[test]
    fn test_parse_negate() {
        let s = parse("(negate 73)").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(expr, Expr::Negate(Box::new(Expr::Num(73))));
    }

    #[test]
    fn test_nested_expr() {
        let s = parse("(add1 (sub1 (negate 73)))").unwrap();
        let expr = parse_expr(&s);
        let expected = Expr::Add1(Box::new(
            Expr::Sub1(Box::new(
                Expr::Negate(Box::new(Expr::Num(73)))
            ))
        ));
        assert_eq!(expr, expected);
    }

    
    #[test]
    fn test_negate_nested_add1() {
        let s = parse("(negate (add1 10))").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), -11);
        assert_eq!(compile_expr(&expr), "mov rax, 10\nadd rax, 1\nneg rax");
    }

    #[test]
    fn test_add1_sub1_combo() {
        let s = parse("(add1 (sub1 100))").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), 100);
        assert_eq!(compile_expr(&expr), "mov rax, 100\nsub rax, 1\nadd rax, 1");
    }

    
    #[test]
    fn test_double_negate() {
        let s = parse("(negate (negate 42))").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), 42);
        assert_eq!(compile_expr(&expr), "mov rax, 42\nneg rax\nneg rax");
    }

    #[test]
    fn test_negate_with_sub1() {
        let s = parse("(negate (sub1 20))").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), -19);
        assert_eq!(compile_expr(&expr), "mov rax, 20\nsub rax, 1\nneg rax");
    }

    #[test]
    fn test_complex_negate() {
        let s = parse("(add1 (negate (sub1 (add1 73))))").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), -72);
        let asm = compile_expr(&expr);
        assert!(asm.contains("neg rax"));
    }

    #[test]
    fn test_simple_number() {
        let s = parse("37").unwrap();
        let expr = parse_expr(&s);
        assert_eq!(eval(&expr), 37);
        assert_eq!(compile_expr(&expr), "mov rax, 37");
    }
}
