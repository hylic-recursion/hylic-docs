# Infrastructure

Four supporting types underpin the funnel executor: a segmented
bump allocator (backing both Arena and ContArena), a Chase-Lev
deque, and a futex-based parking primitive. All are created per fold
in [`run_fold`](pool_dispatch.md) and dropped at fold completion.

## SegmentedSlab\<T\> — the allocation foundation

Arena and ContArena share a common backing store: `SegmentedSlab<T>`.
It grows lazily, never invalidating existing
references. This is the key invariant that makes it safe under the
[CPS walk](cps_walk.md) where `alloc()` and `get()` interleave
with live references during recursive child discovery.

Its slots live in `Segments`, which the
[`StealQueue`](queue_strategies.md) and the `WorkerDeque` use as well. The
first segment has 64 slots, and each one after it twice as many as the one
before. A segment is allocated when its first slot is needed, and by one
thread.

On `alloc()`:
1. `next.fetch_add(1, Relaxed)` returns the index
2. The index gives the segment and the offset
3. The value is written to the slot

`get(idx)` and `take(idx)` read the slot.

There is no maximum capacity.

## Arena\<T\>

Thin wrapper over `SegmentedSlab<T>` for values written once and
read many times. Used for [`ChainNode<H, R>`](continuations.md) —
one slot per multi-child node.

- **`alloc(value) → ArenaIdx`**: delegates to SegmentedSlab. One
  `fetch_add(1, Relaxed)` + one segment pointer load.
- **`get(idx) → &T`**: segment pointer load + slot index. The
  returned reference is stable — subsequent allocs never invalidate it.
- **Drop**: iterates all allocated slots and drops each value, then
  frees all segments.

`ArenaIdx` is `u32`, `Copy` — a plain integer index. No refcount.
Passing an index across threads costs 4 bytes.

## ContArena\<T\>

Same segmented design as Arena, but with move-out semantics:

- **`alloc(value) → ContIdx`**: identical to Arena.
- **`take(idx) → T`**: moves the value OUT of the slot. Called
  exactly once per slot during [`fire_cont`](cascade.md)'s
  `Cont::Direct` handling.

Drop frees segment memory only — every allocated slot was already
`take()`n during the upward cascade. If the fold panics mid-execution,
slots leak (no tracking bitset). This is accepted: panic during fold
is not recoverable.

Used for parent [continuations](continuations.md) in single-child
chains.

## WorkerDeque\<T\>

Chase-Lev work-stealing deque without a ring: positions only grow, in
`Segments`.

The deque provides per-worker local task storage for the
[PerWorker queue strategy](queue_strategies.md):

```dot process
digraph {
  rankdir=LR;
  node [shape=record, fontname="monospace", fontsize=10, style="filled"];

  deque [label="{top (steal FIFO) →|slot 0|slot 1|slot 2|slot 3|← bottom (push/pop LIFO)}", fillcolor="#cce5ff"];
  owner [label="Owner thread\npush/pop", fillcolor="#ffcccc"];
  thief [label="Other threads\nsteal", fillcolor="#ccffcc"];

  owner -> deque [label="bottom"];
  thief -> deque [label="top"];
}
```

- **Owner**: LIFO push/pop from bottom (no atomics in fast path)
- **Stealers**: FIFO steal from top (CAS for contention)
- A stealer reads a task before it owns it. No position that a stealer may
  be reading is written again
- Cache-padded: `bottom` and `top` on separate 128-byte lines

The deque is never full.

## EventCount

Lock-free thread parking via atomic epoch + futex. Used for pool
thread parking and idle worker notification.

The protocol prevents lost wakeups structurally:

```dot process
digraph {
  rankdir=TB;
  node [shape=box, fontname="sans-serif", fontsize=10, style="rounded,filled"];
  edge [fontname="sans-serif", fontsize=9];

  prepare [label="token = prepare()\nepoch snapshot", fillcolor="#f5f5f5"];
  check [label="check condition\n(fold_done? task available?)", fillcolor="#fff3cd"];
  wait [label="wait(token)\nfutex sleep if\nepoch unchanged", fillcolor="#cce5ff"];
  wake [label="notify_one/all\nepoch++ (Release)\nfutex wake", fillcolor="#d4edda"];

  prepare -> check -> wait;
  wake -> prepare [style=dashed, label="woken thread\nre-prepares"];
}
```

- **`prepare() → Token`**: snapshot the epoch (Acquire)
- **`wait(token)`**: futex sleep if epoch unchanged since `prepare()`
- **`notify_one()` / `notify_all()`**: bump epoch (Release) + wake

If a notification fires between `prepare()` and `wait()`, the epoch
has changed and `wait` returns immediately — no lost wakeup.

## Why arenas, not per-node allocation

- **Stable references**: segmented layout means `alloc()` never
  invalidates existing pointers. `Vec`-backed growth would require
  reallocation, breaking live references in `walk_cps`.
- **No refcounting**: `ArenaIdx` is `Copy`. The equivalent
  with per-node allocation would be `Arc<ChainNode>` at ~10-15ns
  per clone/drop.
- **Lazy growth**: memory usage is proportional to actual tree size,
  not a pre-configured maximum. No capacity configuration needed.
- **Bulk cleanup**: arena drop iterates allocated slots + frees
  segments. No per-node free list interaction.

## Streaming sweep and memory footprint

With the [OnArrival accumulation strategy](accumulation.md), child
results are moved out of their slots during the sweep (destructive
read). Each result is borrowed for `fold.accumulate`, then dropped.
This means heap resources owned by result values (Strings, Vecs,
etc.) are freed progressively as the sweep advances — not held
alive until fold completion. See
[Accumulation strategies](accumulation.md) for the sweep mechanics.
