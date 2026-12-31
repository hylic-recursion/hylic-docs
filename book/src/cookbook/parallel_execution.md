# Parallel execution

A tree in two tables: the children of each index, and its value. The same
pair runs on `Fused` and on the funnel, with a pool for one run, for several,
and for several policies. The closures borrow the tables.

[Executors](../guides/execution.md) explains the choices.

```rust
{{#include ../../../src/cookbook/parallel_execution.rs}}
```

Output:

```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__parallel_execution__tests__parallel.snap:5:}}
```
