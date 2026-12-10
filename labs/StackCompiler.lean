namespace Companion

inductive Expr where
  | lit : Int → Expr
  | minus : Expr → Expr → Expr

inductive Instr where
  | push : Int → Instr
  | sub : Instr

def eval : Expr → Int
  | .lit n => n
  | .minus l r => eval l - eval r

def compile : Expr → List Instr → List Instr
  | .lit n, k => .push n :: k
  | .minus l r, k => compile l (compile r (.sub :: k))

def run : List Instr → List Int → Option (List Int)
  | [], s => some s
  | .push n :: k, s => run k (n :: s)
  | .sub :: k, right :: left :: s => run k ((left - right) :: s)
  | .sub :: _, _ => none

theorem compile_correct (e : Expr) (k : List Instr) (s : List Int) :
    run (compile e k) s = run k (eval e :: s) := by
  induction e generalizing k s with
  | lit n => rfl
  | minus l r ihL ihR =>
    simp only [compile, eval]
    rw [ihL, ihR]
    rfl

def sample : Expr := .minus (.lit 12) (.minus (.lit 7) (.lit 2))

example : run (compile sample []) [99] = some [7, 99] := by decide
example : run [.sub] [7] = none := by decide
#eval run (compile sample [.sub]) [99]
#print axioms compile_correct

end Companion
