"""An expression evaluator, continuation compiler, and small stack machine."""
from dataclasses import dataclass
from itertools import product
import unittest


@dataclass(frozen=True)
class Minus:
    left: "Expr"
    right: "Expr"


Expr = int | Minus
Instruction = int | None  # None denotes subtract; an integer pushes a literal.


def evaluate(expr: Expr) -> int:
    if isinstance(expr, int):
        return expr
    return evaluate(expr.left) - evaluate(expr.right)


def compile_into(expr: Expr, tail: list[Instruction]) -> list[Instruction]:
    if isinstance(expr, int):
        return [expr, *tail]
    return compile_into(expr.left, compile_into(expr.right, [None, *tail]))


def run(code: list[Instruction], stack: list[int]) -> list[int] | None:
    # Top is index 0 in this interface; reverse internally for efficient pop.
    data = stack[::-1]
    for instr in code:
        if instr is not None:
            data.append(instr)
        elif len(data) >= 2:
            right = data.pop()
            data.append(data.pop() - right)
        else:
            return None
    return data[::-1]


def demo() -> str:
    expr = Minus(12, Minus(7, 2))
    return f"eval={evaluate(expr)}; continued={run(compile_into(expr, [None]), [99])}"


class CompilerTest(unittest.TestCase):
    def test_all_bounded_programs(self):
        leaves = list(range(-2, 3))
        small = leaves + [Minus(a, b) for a, b in product(leaves, repeat=2)]
        level_two = leaves + [Minus(a, b) for a, b in product(small, repeat=2)]
        stacks = [[], [99], [2, -3]]
        tails = [[], [None], [4, None], [None, None]]
        for expr, stack, tail in product(level_two, stacks, tails):
            self.assertEqual(run(compile_into(expr, tail), stack),
                             run(tail, [evaluate(expr), *stack]))

    def test_order_and_underflow(self):
        self.assertEqual(demo(), "eval=7; continued=[92]")
        self.assertIsNone(run([None], [7]))


if __name__ == "__main__":
    print(demo())
