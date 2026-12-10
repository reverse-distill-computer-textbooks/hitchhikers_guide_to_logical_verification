# The Hitchhiker’s Guide to Logical Verification: study companion

Original study notes for the [2026 Desktop Edition](https://github.com/lean-forward/logical_verification_2026/tree/460f6be0846eefc3d9441e4e48d75753fcfe1709) by Anne Baanen, Alexander Bentkamp, Jasmin Blanchette, Xavier Généreux, Johannes Hölzl, and Jannis Limperg, dated January 30, 2026. Covers all fourteen chapters, with original examples and exam checks. The book teaches Lean 4; Isabelle/HOL is a separate proof assistant.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` from this repository and open [localhost:8000](http://127.0.0.1:8000/). The reader loads Markdown over HTTP and uses pinned CDN libraries. You can also read [Start here](chapters/start.md) on GitHub.

## Run the compiler example

Lean 4.24.0 matches the upstream edition’s toolchain; this lab requires no Mathlib. Python 3.10+ and stable Rust run the bounded tests. With [Elan](https://lean-lang.org/install/) installed, the included toolchain file selects the right Lean version.

```sh
lean labs/StackCompiler.lean
python3 -m unittest discover -s labs -p 'stack_compiler.py'
python3 labs/stack_compiler.py
rustc --edition=2021 --test labs/stack_compiler.rs -o /tmp/stack-compiler-tests
/tmp/stack-compiler-tests
rustc --edition=2021 labs/stack_compiler.rs -o /tmp/stack-compiler
/tmp/stack-compiler
```

The Lean theorem is general over expressions, initial stacks, and remaining code. The Python and Rust suites test 10,860 bounded combinations each; they also check subtraction order and underflow. This is not a proof about either port's implementation. The Rust port uses fixed-width integers, so its tests use bounded operands; Lean and Python use arbitrary-precision integers.

The companion uses its own examples, diagrams, and prose. Its license applies to the original companion, not to the source textbook or upstream exercises.
