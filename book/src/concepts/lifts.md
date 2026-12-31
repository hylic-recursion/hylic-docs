# Lifts

A lift takes a pair to another pair:

```text
(ψ, φ) ↦ (ψ′, φ′)
```

The methods of `Hylo` are lifts, and they chain:

```rust
{{#include ../../../src/docs_examples.rs:lift_chain}}
```

## How they are made

Each lift is a struct around the half that it changes. `wrap_init` puts one
around the algebra:

```rust
{{#include ../../../../hylic/src/hylo/algebras.rs:wrap_init}}
```

The compiler sees the whole chain as one type. It can inline it, and it knows
whether the chain can go to other threads, since that follows from the parts.

## Their laws

| lift | law |
|---|---|
| `zip(χ)` | `h⟨φ, χ⟩ = ⟨h φ, h χ⟩` |
| `zipmap(f)` | `fst ∘ h′ = h` |
| `explain()` | `out ∘ h′ = h` |
| `describe(emit)` | `h′ = h` |
| `iso(to, from)` | `h′ = to ∘ h`, where `from ∘ to = id` |
| `map_n(to, from)` | `h′ ∘ to = h`, where `from ∘ to = id` |
| `memoize_by(key)` | `h′ = h`, where equal keys have equal children |
| `with_path()` | `h′ ∘ Path::root = h` |

They hold on every executor, and hylic's tests check them on both. `filter`
and the `wrap_` lifts change the computation, so they have none.

## Your own

A function from a pair to a pair is a lift:

```rust
{{#include ../../../src/docs_examples.rs:own_lift}}
```

One that no combination gives is an algebra or a coalgebra around another:

```rust
{{#include ../../../src/docs_examples.rs:own_algebra}}
```

`by_ref` borrows a pair, for a chain that should leave the original as it is.

A lift may change the node type as well, and give each node something to know
about its surroundings. [Streaming out of a tree](../cookbook/streaming.md)
uses that to write output in order while the tree is still running.
