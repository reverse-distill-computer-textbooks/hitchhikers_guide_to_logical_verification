#[derive(Clone)]
enum Expr { Lit(i64), Minus(Box<Expr>, Box<Expr>) }
#[derive(Clone, Copy)]
enum Instr { Push(i64), Sub }
use Expr::{Lit, Minus};
use Instr::{Push, Sub};

fn minus(a: Expr, b: Expr) -> Expr { Minus(Box::new(a), Box::new(b)) }

fn evaluate(e: &Expr) -> i64 {
    match e { Lit(n) => *n, Minus(l, r) => evaluate(l) - evaluate(r) }
}

// Equivalent to emitting into a continuation; use a vector to avoid copying it.
fn emit(e: &Expr, code: &mut Vec<Instr>) {
    match e {
        Lit(n) => code.push(Push(*n)),
        Minus(l, r) => { emit(l, code); emit(r, code); code.push(Sub); }
    }
}

fn compile_into(e: &Expr, tail: &[Instr]) -> Vec<Instr> {
    let mut code = Vec::new();
    emit(e, &mut code);
    code.extend_from_slice(tail);
    code
}

fn run(code: &[Instr], stack: &[i64]) -> Option<Vec<i64>> {
    // The interface puts the top first. Internally the vector end is the top.
    let mut data: Vec<_> = stack.iter().rev().copied().collect();
    for instr in code {
        match *instr {
            Push(n) => data.push(n),
            Sub => { let r=data.pop()?; let l=data.pop()?; data.push(l-r); }
        }
    }
    data.reverse();
    Some(data)
}

fn demo() -> String {
    let e = minus(Lit(12), minus(Lit(7), Lit(2)));
    format!("eval={}; continued={:?}", evaluate(&e),
            run(&compile_into(&e, &[Sub]), &[99]).unwrap())
}

fn main() { println!("{}", demo()); }

#[cfg(test)]
mod tests {
    use super::*;
    fn extend(children: &[Expr]) -> Vec<Expr> {
        let mut out: Vec<_> = (-2..=2).map(Lit).collect();
        for a in children {
            for b in children {
                out.push(minus(a.clone(), b.clone()));
            }
        }
        out
    }

    #[test]
    fn all_bounded_programs() {
        let leaves: Vec<_> = (-2..=2).map(Lit).collect();
        for e in extend(&extend(&leaves)) {
            for stack in [&[][..], &[99], &[2, -3]] {
                for tail in [&[][..], &[Sub], &[Push(4), Sub], &[Sub, Sub]] {
                    let mut expected = vec![evaluate(&e)];
                    expected.extend_from_slice(stack);
                    assert_eq!(run(&compile_into(&e, tail), stack), run(tail, &expected));
                }
            }
        }
    }

    #[test]
    fn order_and_underflow() {
        assert_eq!(demo(), "eval=7; continued=[92]");
        assert_eq!(run(&[Sub], &[7]), None);
    }
}
