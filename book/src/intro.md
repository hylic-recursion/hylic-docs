# hylic

A Rust library for computations over trees.

A tree computation has two halves. One says what the children of a node
are, the other says what a node comes to once its children are done. hylic
keeps the two apart and lets an executor run them, on one thread or on
many:

```rust
{{#include ../../src/docs_examples.rs:dir}}
```

```rust
{{#include ../../src/docs_examples.rs:first}}
```

`treeish_in` gives the shape, `fold` gives the computation, and `hylo` pairs
them. `Fused` is plain recursion. The [funnel](./funnel/overview.md) is a
work-stealing pool that takes in the children in their order, so both give
the same result.

The tree doesn't have to exist. Its nodes can be numbers, indices into a
table, or files that are read when their turn comes. Each node lives as long
as it is needed.

Between the halves and the executor there are [lifts](./concepts/lifts.md):
they take a pair and give another. One adds a second computation to the same
pass, one cuts branches off, one records how each result came about.

## Where to go

- The [quick start](./quickstart.md) builds a first computation.
- [The two halves and the executor](./concepts/hylomorphism.md) has the whole
  design on one page.
- The [cookbook](./cookbook/fibonacci.md) has complete programs.
- [Moving from 0.8](./moving.md) shows what changes in existing code.
- The [benchmarks](./cookbook/benchmarks.md) compare the funnel with rayon.
