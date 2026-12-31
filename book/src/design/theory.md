# Theory

hylic's traits are the parts of a hylomorphism, and its algebra has a form
that is worth comparing with the monoidal one.

## The hylomorphism

Let `F X = N × [X]`: a node, and something for each child. A coalgebra
`N → F N` unfolds a tree, an algebra `F R → R` folds one, and

```text
h = φ ∘ F h ∘ ψ
```

does both without the tree in between. It is a catamorphism after an
anamorphism, fused. Classical recursion schemes put the shape of a tree into
a type, as the fixed point of `F`. Here the shape is a function, so one node
type can have many shapes, and a shape need not be stored anywhere.

| | |
|---|---|
| ψ, the coalgebra | `Coalgebra<N>` |
| φ, the algebra | `Algebra<N>` |
| `h` | `Executor::run` |
| `[N]`, a list by its fold | `&mut dyn FnMut(&mut dyn FnMut(N))` |
| the banana-split law | `zip` |
| a map of algebras | a lift |
| a catamorphism that keeps its history | `explain` |

## The algebra in three steps

φ takes all results of a node at once. An executor has them one at a time, so
the algebra has a state `H` that takes them in:

```text
init : N → H        accumulate : H × R → H        finalize : H → R

φ(n, rs) = finalize (foldl accumulate (init n) rs)
```

This is a Moore machine for each node, and the form that Gonzalez' `foldl`
gives to left folds. From outside, `H` doesn't show: an algebra is
`∃H. (N → H) × (H × R → H) × (H → R)`. In Rust it is an associated type,
since an executor has to store it.

```dot process
digraph bracket {
    rankdir=TB;
    node [fontname="sans-serif", fontsize=9, shape=box, style="rounded,filled"];
    edge [fontname="sans-serif", fontsize=8];

    subgraph cluster_child1 {
        label="child 1"; labeljust=l; style="rounded,filled";
        fillcolor="#f1f8e9"; color="#a5d6a7"; fontname="sans-serif"; fontsize=9;
        c1_init [label="init : N → H", fillcolor="#c8e6c9"];
        c1_fin  [label="finalize : H → R", fillcolor="#bbdefb"];
        c1_init -> c1_fin;
    }
    subgraph cluster_child2 {
        label="child 2"; labeljust=l; style="rounded,filled";
        fillcolor="#f1f8e9"; color="#a5d6a7"; fontname="sans-serif"; fontsize=9;
        c2_init [label="init : N → H", fillcolor="#c8e6c9"];
        c2_fin  [label="finalize : H → R", fillcolor="#bbdefb"];
        c2_init -> c2_fin;
    }
    subgraph cluster_parent {
        label="parent"; labeljust=l; style="rounded,filled";
        fillcolor="#f1f8e9"; color="#a5d6a7"; fontname="sans-serif"; fontsize=9;
        p_init [label="init : N → H", fillcolor="#c8e6c9"];
        p_acc1 [label="accumulate : H × R → H", fillcolor="#c8e6c9"];
        p_acc2 [label="accumulate : H × R → H", fillcolor="#c8e6c9"];
        p_fin  [label="finalize : H → R", fillcolor="#bbdefb"];
        p_init -> p_acc1 -> p_acc2 -> p_fin;
    }
    c1_fin -> p_acc1 [label="R", color="#1565c0", fontcolor="#1565c0"];
    c2_fin -> p_acc2 [label="R", color="#1565c0", fontcolor="#1565c0"];
}
```

A heap stays within its node. It can be a `Vec` that grows, while the result
is an `Arc<[T]>` that is shared.

## The monoidal form

Milewski's [monoidal
catamorphism](https://bartoszmilewski.com/2020/06/15/monoidal-catamorphisms/)
splits an algebra in another way: `s : a → m` scatters into a monoid
`(m, ⊕, ε)`, the tree is combined with `⊕`, and `g : m → b` gathers once, at
the root.

| | hylic | monoidal |
|---|---|---|
| from a node | `init : N → H` | `s : a → m` |
| combine | `accumulate : H × R → H` | `⊕ : m × m → m` |
| out | `finalize : H → R`, at each node | `g : m → b`, at the root |
| between nodes | `R` | `m` |

**The monoidal form is a special case.** Take `H = R = m`, `init = s`,
`accumulate = ⊕` and `finalize = id`. A node then comes to
`s(n) ⊕ r₁ ⊕ r₂ …`, as it does there, and `g` is applied to the root's
result.

The converse needs `H = R`, `finalize = id` and an associative `accumulate`
with a unit. Sums, unions and concatenations have that. These don't:

- **Counting children.** `accumulate((s, c), r) = (s + r, c + 1)` counts
  calls, so grouping changes it.
- **Brackets.** With `finalize(h) = "[" h "]"` the grouping is the output.

In algebraic words, `accumulate` is an action of `R` on `H`. A monoid acting
on itself is the case `H = R`.

## What associativity would buy

With a monoid, neighbours can be combined before the ones to their left are
done, and `n` children take `O(log n)` steps. The funnel doesn't do that. It
runs the children in parallel and takes their results in from left to right.
So it asks nothing of `accumulate`, and each result is dropped once it is in.

Where the combining itself is the work, put the grouping into the tree: a ψ
that inserts balanced nodes between a parent and its children gives the same
depth.

## The entry

A run from seeds starts where there is no node. Its labels are `N + E`, and
both halves are defined on the sum:

```text
[ψ, enter] : N + E → [N]        [init, enter] : N + H₀ → H
```

`E` occurs once, at the top. So the sum isn't formed: the run is
`forest(enter h₀, enter e)`, and `h = forest ∘ ⟨init, ψ⟩` below it.

## Reading

- Meijer, Fokkinga, Paterson. *Functional Programming with Bananas, Lenses,
  Envelopes and Barbed Wire* (1991).
- Milewski. [Monoidal
  Catamorphisms](https://bartoszmilewski.com/2020/06/15/monoidal-catamorphisms/)
  (2020).
- Gonzalez. [foldl](https://hackage.haskell.org/package/foldl).
- Kmett. [recursion-schemes](https://hackage.haskell.org/package/recursion-schemes).
- Malick. [recursion.wtf](https://recursion.wtf/), recursion schemes in Rust.
