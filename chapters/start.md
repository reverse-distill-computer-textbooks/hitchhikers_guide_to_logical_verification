# Start here

This companion follows the four parts of the authors’ [2026 Desktop Edition](https://github.com/lean-forward/logical_verification_2026/tree/460f6be0846eefc3d9441e4e48d75753fcfe1709). Each chapter teaches its material on its own: definitions and inference rules, original Lean code with goal states, worked examples, exam traps and practice problems with full solutions. The original remains the reference for its own exercises and bibliography; the examples and questions here are different.

## How to study the four parts

- **Chapters 1–4:** predict the type or goal before running a tactic. Compare the proof you build with the function it elaborates to.
- **Chapters 5–8:** decide whether recursion is on data or on evidence, and distinguish tactics that generate proofs from the kernel that checks them.
- **Chapters 9–11:** write down the observable behavior before proving that two implementations agree.
- **Chapters 12–14:** pay attention to which mathematical facts you can compute, which are propositions, and which depend on a nonconstructive choice.

## Lab: prove a stack compiler correct

The language has integer literals and subtraction. Compile the left expression, compile the right one, then emit a subtraction instruction. The machine pops the right value first because it was pushed last. For `12 − (7 − 2)`, the evaluator gets 7. If the stack initially contains 99 and the continuation is another subtraction, the final result is 92.

![Compilation pushes 12, 7, and 2. The first subtraction replaces 7 and 2 with 5. The next one replaces 12 and 5 with 7.](../assets/stack-steps.svg)

The invariant covers **any** initial stack and continuation. In familiar code, picture the assertion this way:

```text
vm(compile(expression, tail), stack)
    == vm(tail, [evaluate(expression)] + stack)
```

An empty stack and empty tail suffice for a demo, but that statement is too weak for induction. When proving a subtraction case, the left subtree's continuation includes the right subtree and the subtraction, and the right subtree starts with the left result already on its stack. Generalizing both arguments gives the induction hypothesis you actually need. Both sides also agree if the continuation underflows.

- [Lean proof and examples](../labs/StackCompiler.lean)
- [Python evaluator, VM, and tests](../labs/stack_compiler.py)
- [Rust evaluator, VM, and tests](../labs/stack_compiler.rs)
