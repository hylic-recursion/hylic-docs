# Ticket System: one countdown

Each multi-child node has K+1 concurrent events: K child deliveries
and 1 `set_total`. A single counter determines which event is
last — the **finalizer**. No separate counters, no missed completions.

## The problem

`graph.visit` produces children through a push callback. Workers may
complete and deliver results before the iterator finishes. Two things
happen concurrently:

1. **Child deliveries**: each result written to a slot. Multiple
   threads, unpredictable order.
2. **`set_total`**: after `graph.visit` returns, the child count is
   recorded.

Exactly one thread must detect that ALL events have occurred and
perform the finalization.

## Why two separate variables fail (Dekker race)

With `delivered: AtomicU32` and `total_known: AtomicBool` separately:

- Thread A (delivering child K): `delivered.fetch_add(1)`, then
  checks `total_known.load()` → sees `false` (stale)
- Thread B (set_total): `total_known.store(true)`, then checks
  `delivered.load()` → sees `K-1` (stale)

Neither sees the complete state. Both exit. The fold hangs.

## The solution: one countdown

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/cps/chain.rs:fold_chain_struct}}
```

`remaining` is the total minus the deliveries. It is negative until the
total is set.

## How it works

Each event changes `remaining` once and looks at what it was before:

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/cps/chain.rs:tickets}}
```

The event that brings it to 0 is the last one.

## State transition examples

Two deliveries before `set_total`:

```dot process
digraph {
  rankdir=LR;
  node [shape=box, fontname="monospace", fontsize=10];
  s0 [label="0"];
  s1 [label="-1"];
  s2 [label="-2"];
  s3 [label="1"];
  s4 [label="0: finalizer", style="filled", fillcolor="#d4edda"];
  s0 -> s1 [label="deliver"];
  s1 -> s2 [label="deliver"];
  s2 -> s3 [label="set_total(3)"];
  s3 -> s4 [label="deliver"];
}
```

All deliveries before `set_total`, which then finalizes:

```dot process
digraph {
  rankdir=LR;
  node [shape=box, fontname="monospace", fontsize=10];
  s0 [label="0"];
  s1 [label="-1"];
  s2 [label="-2"];
  s3 [label="-3"];
  s4 [label="0: finalizer", style="filled", fillcolor="#d4edda"];
  s0 -> s1 [label="deliver"];
  s1 -> s2 [label="deliver"];
  s2 -> s3 [label="deliver"];
  s3 -> s4 [label="set_total(3)"];
}
```

## Why the tickets are AcqRel

`fetch_add` operations on one atomic word are totally ordered under any
memory ordering, so even relaxed tickets pick exactly one finalizer.

The finalizer also reads the slots, the overflow buffers and the heap,
and other threads wrote those. With `AcqRel`, each ticket publishes what
its thread wrote before it, and the last ticket acquires all of them.

## The exactly-one-finalizer proof

**Claim**: For K children, exactly one of K+1 events identifies
itself as the finalizer.

**Proof**: The K+1 operations on `remaining` are totally ordered. Before
`set_total` the value only falls from 0, so no event brings it to 0. From
`set_total` on it is the number of deliveries still to come, and it
reaches 0 once: with `set_total` if none are left, else with the last
delivery.
