# Seeds and entries

Often a node knows its children only by name. A module lists the names of
what it needs, and a file has to be read before there is a module. The name
is a seed:

```text
seeds : N → [S]
grow  : S → N
ψ     = map grow ∘ seeds
```

`grown` makes ψ from the two:

```rust
{{#include ../../../src/docs_examples.rs:seeds}}
```

## Where a run enters

Such a run has names to start from and no node. It starts above the roots:
`run_from` takes an entry and a heap. The coalgebra makes roots from the
entry, the algebra makes a heap of its own from the one given, and then

```text
forest(heap, roots) = finalize (foldl accumulate heap (map h roots))
```

```rust
{{#include ../../../../hylic/src/hylo/mod.rs:run_from}}
```

Both sides say what they do with an entry:

```rust
{{#include ../../../../hylic/src/hylo/entry.rs:enter}}
```

A `grown` coalgebra enters at a slice of seeds, any other at a slice of
nodes. A `fold` enters with a heap. Every lift passes the entry on, so a
`filter` also filters the roots.

An entry can be a type of your own. Implement the two traits for it, and a
run reads `resolve.run_from(&exec, &request, &request)`.

## Errors

A seed may not grow. Then the node is an `Either<Error, Node>`, and an error
has no children. `seeds_for_fallible` turns the seeds of a node into those of
such a one. [Module resolution](../cookbook/module_resolution.md) is a whole
program with it.
