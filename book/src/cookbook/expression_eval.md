# Expression evaluation

Evaluate an AST bottom-up. Each operator combines its results in
its own way, so `vec_fold` collects them first.

```rust
{{#include ../../../src/cookbook/expression_eval.rs}}
```

Output:

```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__expression_eval__tests__expr_eval.snap:5:}}
```
