# Streaming out of a tree

A tree computation gives one result at the end. Often part of that result is
large and could leave much earlier: the pages of a document, the rows of an
export, the files of an archive. This chapter builds a way to write while a tree runs, on several threads, with the output in order.
It takes about a hundred lines on top of hylic's public traits.

The example is a parallel `zip`. A zip file has the compressed files one
after another and an index at the end, with the position of each. So there
are two things to compute. The files are large, and each can leave as soon as
its turn comes. The index is small, and needs the whole tree.

## The idea

Split the result of a node in two: what it has **written**, and what its
parent has to know.

```text
Out = [O] × R
```

`[O]` only ever grows at its end. A parent appends what its children have
written, in order, and looks at none of it. In algebraic terms `[O]` is a free
monoid, and the algebra only multiplies in it. Concatenation is associative,
so it makes no difference when it is done, or by whom.

So a node near the root can have a *place in the
output* before it has anything to put there. Its output goes to that place, and its parent gets an empty list. Deep in the tree, where nodes are
small and many, output goes up with the result as usual.

```dot process
digraph cut {
    rankdir=TB; ordering=out;
    node [fontname="sans-serif", fontsize=10, shape=box, style="rounded,filled", fillcolor="#fff3cd"];
    edge [fontname="sans-serif", fontsize=9, dir=back];
    root [label="root"];
    a [label="a"]; b [label="b"];
    a1 [label="a1", fillcolor="#d4edda"]; a2 [label="a2", fillcolor="#d4edda"]; b1 [label="b1", fillcolor="#d4edda"];
    out [label="output, in order", shape=box, style=filled, fillcolor="#cce5ff"];
    root -> a [label="R"]; root -> b [label="R"];
    a -> a1 [label="[O] × R"]; a -> a2 [label="[O] × R"]; b -> b1 [label="[O] × R"];
    out -> root [label="[O]", color="#1565c0", constraint=false];
    out -> a [label="[O]", color="#1565c0"];
    out -> b [label="[O]", color="#1565c0"];
}
```

The computation is written once and knows nothing of this. Where the cut lies
is an argument of the run.

## An algebra that writes

It has the three steps of an algebra, and the first and last can write:

```rust
{{#include ../../../src/cookbook/streaming.rs:writing}}
```

## Places

A place is a channel. It can hold items, and further places within it:

```rust
{{#include ../../../src/cookbook/streaming.rs:place}}
```

`read` goes through them from left to right. In a place whose node is still
at work, it waits. Items of later places wait in their channels.

## ψ′ gives out the places

The coalgebra hands over children in order. Each gets its place just before,
so the places are in order however the children run:

```rust
{{#include ../../../src/cookbook/streaming.rs:places}}
```

The nodes are now `Placed<N, O>`. An executor takes any node type, so a node
can carry whatever it should know about its surroundings.

## φ′ uses them

```rust
{{#include ../../../src/cookbook/streaming.rs:written}}
```

A node with a place sends what it writes. It also sends on what its children
return, if they have no places of their own. A node without a place keeps
everything for its parent.

## Running it

```rust
{{#include ../../../src/cookbook/streaming.rs:stream}}
```

The reader runs on the calling thread and sees an ordinary iterator. The
threads are scoped, so the graph, the algebra and the reader may all borrow.
A reader that stops early closes the channel, and the tree gets no further
children above the cut.

The law is that the cut makes no difference, on any executor:

```rust
{{#include ../../../src/cookbook/streaming.rs:law}}
```

## A parallel zip

The nodes come from paths, as in [Seeds and entries](../concepts/seeds.md):

```rust
{{#include ../../../src/cookbook/streaming.rs:entry}}
```

A file can't know its position in the archive while those before it are still
being compressed. So each node counts from its own beginning, and its parent
moves it to where it belongs:

```rust
{{#include ../../../src/cookbook/streaming.rs:packed}}
```

`append` is associative too, which is why this works for any tree. The rest
is short:

```rust
{{#include ../../../src/cookbook/streaming.rs:zip}}
```

`zip` writes each file as soon as those before it are written. The index
comes up the tree in the meantime, and goes last.

This is the source of Rust's standard library, 4260 files with 150 MB, on a
desktop that was also doing other work:

| threads | first bytes | done |
|---|---|---|
| 1 | 1 ms | 5.0 s |
| 8 | 2 ms | 0.68 s |

Both archives are the same, byte for byte. To try it:

```bash
cargo run --release --example zip -- some/folder 7 > folder.zip
```

## Where to cut

**Every place costs a channel.** Next to compressing a file that is nothing,
so `zip` gives one to each node. For nodes that only take nanoseconds, put
the cut where a subtree has some work in it.

**Below the cut, the policy decides how early output leaves.** With
`OnFinalize`, the default, a node takes in its children when all are done.
With `OnArrival` it takes in each as soon as those before it are in, and
sends it on:

```rust
{{#include ../../../src/cookbook/streaming.rs:early}}
```

**The channels have no limit.** If the reader is slow, output waits in
memory. A limit could stop the run for good: all threads would wait for room
in later places, while the reader waits for an earlier one that has no thread
left to fill it.

## Other uses

The same wrapper fits wherever the bulk of the output is in tree order and a
small summary goes up:

- a document rendered to HTML, with its table of contents as the result;
- code generated for a syntax tree, with the symbol table as the result;
- a backup, with the hash of each folder as the result.

Only `Writing` changes.
