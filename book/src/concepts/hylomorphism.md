# The two halves and the executor

A computation over a tree is

```text
h = φ ∘ F h ∘ ψ          F X = N × [X]
```

ψ gives the children of a node, `h` runs on each of them, and φ makes one
result from the node and the results of its children. hylic has a trait for
each of the three.

## ψ, the coalgebra

```rust
{{#include ../../../../hylic/src/coalgebra.rs:coalgebra_trait}}
```

`visit` hands over the children one at a time. An executor can start on the
first while the second is still being found, and no list has to be built.
[The shape of a tree](../guides/treeish.md) has the ways to make one.

## φ, the algebra

```rust
{{#include ../../../../hylic/src/algebra.rs:algebra_trait}}
```

φ takes a node and *all* its results. An algebra takes them one at a time, so
it has three steps and something to hold in between, the heap. A heap belongs
to one node. Between nodes there are only results.
[What a tree comes to](../guides/fold.md) goes through the steps.

## h, the executor

```rust
{{#include ../../../../hylic/src/exec/mod.rs:executor_trait}}
```

`run` starts at a node. `forest` starts above the roots, with a heap that
comes from elsewhere, and `run` is defined by it.
[Seeds and entries](./seeds.md) uses it directly.

The sequential executor is these lines:

```rust
{{#include ../../../../hylic/src/exec/variant/fused/mod.rs:run_inner}}
```

## What each part asks for

The traits ask for nothing beyond their methods. Each executor says in its
impl what it needs. `Fused` needs nothing more. The funnel needs what
crosses its threads to be able to:

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/mod.rs:funnel_bounds}}
```

Nodes, heaps and results move between threads, so they are `Send`. The two
halves are used by all threads at once, so they are `Sync`. Neither side has
to be `'static` or `Clone`.

## Everything is used once

A node goes to one evaluation, a result to one parent, a heap to one
`finalize`. The signatures say so by taking them by value. A fold that
builds a tree therefore moves its children into it.

## The pair

`Hylo` holds a ψ and a φ over the same nodes:

```rust
{{#include ../../../../hylic/src/hylo/mod.rs:hylo_struct}}
```

It has `run`, and the [lifts](./lifts.md) as methods.
