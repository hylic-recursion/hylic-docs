# φ: what a tree comes to

An algebra has three steps:

```text
init        &N → Heap
accumulate  &mut Heap × Out → ()        for each child, in order
finalize    Heap → Out
```

The heap and the result may be of different types. Here lines are collected
in a `Vec` and leave as one string:

```rust
{{#include ../../../src/docs_examples.rs:heap_differs}}
```

Children arrive in their order on every executor. `accumulate` may depend on
it.

The triple `(init, accumulate, finalize)` is the algebra. `fold` returns that
triple, and gives the closures types to go by:

```rust
{{#include ../../../../hylic/src/algebra.rs:steps}}
```

## In one step

Where a node needs all its results at once, `vec_fold` collects them:

```rust
{{#include ../../../src/docs_examples.rs:vec_fold}}
```

[Expression evaluation](../cookbook/expression_eval.md) uses it to treat each
operator in its own way.

## Changing the computation

| lift | result |
|---|---|
| `zip(other)` | both, in one pass |
| `zipmap(f)` | the result, and what `f` makes of it |
| `iso(to, from)` | the result in another form |
| `wrap_init(w)`, `wrap_accumulate(w)`, `wrap_finalize(w)` | what `w` makes of it; it may call the original step |
| `explain()`, `describe(emit)` | see [Explaining a result](../cookbook/explainer.md) |

`iso` asks for both directions because a result goes up as well as in: the
parent's `accumulate` still takes the original type.

## Ready-made

`count`, `depth` and `vec_fold` are in the prelude, as is `TreeFormatCfg`,
which writes a tree as text.
