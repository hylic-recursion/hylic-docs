# Storage and threads

A pair is made of closures, so its type has no short name. Three things
follow.

**A function returns it as `impl`:**

```rust,ignore
fn sizes() -> Hylo<u64, impl Coalgebra<u64>, impl Algebra<u64, Out = usize>>
```

**A struct holds it behind a pointer.** `SharedTreeish` and `SharedFold` are
`Arc`s of the two traits. A pointer to a coalgebra is one itself, and the
same goes for an algebra:

```rust
{{#include ../../../src/docs_examples.rs:storage}}
```

The coalgebra says `as SharedTreeish<u64>` because `hylo` takes many forms of
ψ, and so can't guess the type to convert to.

`&T`, `Rc<T>` and `Box<T>` work as well. A call through a pointer cannot be
inlined; put the pointer around the whole chain and it is one call per step,
however many lifts are inside.

**Whether it can go to other threads is up to what it holds.** This one
counts in an `Rc`, so it runs on `Fused`:

```rust
{{#include ../../../src/docs_examples.rs:not_send}}
```

The funnel would refuse it, and the compiler names the captured variable.

A pair may also borrow. The funnel returns once all its threads have left the
run, so a borrow that lives as long as the call is enough.
