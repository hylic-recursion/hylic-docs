# Explaining a result

`explain` returns each result with all that led to it:

```rust
{{#include ../../../src/docs_examples.rs:explain}}
```

A `Trace` has the node, the heap before any child, each child's result with
the heap after it, and the last heap. Each child's result is explained in
turn, so the whole tree is there to walk. At the entry of a run the node is
`None`.

Everything is kept until the end, and heaps and results are cloned at each
step. `describe` shows each node as it closes and keeps nothing:

```rust
{{#include ../../../src/docs_examples.rs:describe}}
```

`brief` and `full` write a trace as text. On the funnel the lines come in the
order in which nodes close.
