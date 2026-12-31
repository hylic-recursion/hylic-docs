# ψ: the shape of a tree

A coalgebra gives the children of a node, in order. `ψ : N → [N]` is a
function, so a function can be one. An algebra is the triple of its steps, so
three functions in a row can be one too:

```rust
{{#include ../../../src/docs_examples.rs:functions}}
```

`hylo` takes ψ in any of these forms:

| form | |
|---|---|
| `&N → [N]` | any node |
| `N → [N]` | a node that is `Copy`, such as a number or a reference |
| `(&N, &mut dyn FnMut(N))` | calls back with each child |
| a `Coalgebra<N>` | the trait itself |

`[N]` is anything that iterates.

## Naming the form

A constructor makes the same coalgebra and says which form it has. That is
needed in two places. A closure over a tree in memory needs `treeish_in`,
which tells the compiler that the children live as long as the tree. And a
coalgebra that is kept, or passed to a function that wants a `Coalgebra`, has
to be made first:

```rust
{{#include ../../../src/docs_examples.rs:trees}}
```

| | the closure returns | a node is |
|---|---|---|
| `treeish_in` | a slice of the parent | a reference, `&T` |
| `treeish` | anything that iterates | a value |
| `treeish_visit` | nothing, it calls back | either |

A type of your own can be one too:

```rust
{{#include ../../../src/docs_examples.rs:struct_coalgebra}}
```

## Trees in memory

A tree in memory has references as its nodes. A closure over them has two:
`|d: &&Dir|` borrows a node that is itself a `&Dir`.

A function that returns such a closure has to say how long the tree lives,
once for all its places:

```rust,ignore
fn logged<'t>(log: &Mutex<Vec<String>>) -> impl Fn(&&'t Dir, &dyn Fn(&&'t Dir) -> u64) -> u64
```

With `&&Dir` alone it compiles, and the methods of the pair that receives it
are then reported as missing.

## Changing the shape

| lift | children |
|---|---|
| `filter(keep)` | those that `keep` accepts |
| `wrap_visit(w)` | what `w` hands over; it may ask the original |
| `memoize_by(key)` | found once for each key |
| `map_n(to, from)` | the same, as another type |
| `with_path()` | the same, each with the way to it from the root |

`memoize_by` keeps the children of a node, for a graph in which many ways
lead to the same one. The results are still computed for each way.
[Transformations](../cookbook/transformations.md) shows the difference in
visits.

A graph with a cycle is an endless tree. [Cycle
detection](../cookbook/cycle_detection.md) puts the way so far into the node
and stops where it repeats.
