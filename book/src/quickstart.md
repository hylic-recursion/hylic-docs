# Quick start

```toml
[dependencies]
hylic = "0.9"
```

Take a directory with a size of its own and directories in it:

```rust
{{#include ../../src/docs_examples.rs:dir}}
```

Its total size is its own and that of each child. That takes a shape, a
computation and an executor:

```rust
{{#include ../../src/docs_examples.rs:first}}
```

`fold` takes three functions. The first makes a node's heap, here from its
own size. The second takes the result of one child into the heap. The third
turns the heap into the node's result.

The nodes of this tree are references, `&Dir`, because the tree lies in
memory. That is why the first function receives a `&&Dir`.

## More in the same pass

A pair has methods that make other pairs from it:

```rust
{{#include ../../src/docs_examples.rs:lift_chain}}
```

## On several threads

The executor is an argument of `run`, and nothing else changes. `funnel`
starts its threads for one run, or keeps them for several:

```rust
{{#include ../../src/docs_examples.rs:executors}}
```

## Next

[The two halves and the executor](./concepts/hylomorphism.md) explains the
design. [Seeds and entries](./concepts/seeds.md) is for trees that are
discovered on the way, such as dependencies.
