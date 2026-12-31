# Pool and Dispatch

The pool provides persistent threads. The executor provides the work.
A `Job` bridges them. The `dispatch` function
encapsulates the full lifecycle: publish → body → seal → latch.

## PoolState

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/pool.rs:pool_state}}
```

- `job_ptr`: points to a stack-local `Job` during dispatch, null
  otherwise
- `in_job`: threads currently in the job-handling region (the latch
  counter)
- `wake`: futex-based `EventCount` for thread parking
- `dispatch_lock`: serializes folds (one fold at a time per pool)

## Job

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/pool.rs:job_struct}}
```

The function runs `worker_entry` on the state of the fold, which lies on the
caller's stack. The pool keeps a pointer to the job without its lifetime, and
the latch below upholds it. This is the one place where a lifetime is erased.

## The dispatch lifecycle

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/pool.rs:dispatch}}
```

```dot process
digraph {
  rankdir=TB;
  node [shape=box, fontname="sans-serif", fontsize=10, style="rounded,filled", fillcolor="#f5f5f5"];
  edge [fontname="sans-serif", fontsize=9];

  publish [label="Publish\njob_ptr.store(Release)\nwake.notify_all()", fillcolor="#fff3cd"];
  body [label="Body\nwalk_cps + help loop\n(caller is a worker)", fillcolor="#d4edda"];
  seal [label="Seal\njob_ptr.store(null, SeqCst)", fillcolor="#cce5ff"];
  latch [label="Latch\nwhile in_job > 0: wait", fillcolor="#f8d7da"];
  ret [label="Return result\nstack safe to destroy", fillcolor="#d4edda"];

  publish -> body -> seal -> latch -> ret;
}
```

1. **Publish**: store the `Job` pointer, wake all threads
2. **Body**: the caller participates in the fold (walk root, help loop)
3. **Seal**: clear `job_ptr` — no new threads can enter
4. **Latch**: wait until `in_job == 0` — all threads have left the
   job-handling region. The wait has no limit
5. **Return**: the `Job` and `FoldState` on the stack are safe to drop

The body knows nothing about pool lifecycle — it's pure fold logic.
All synchronization is dispatch's responsibility.

## Pool thread

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/pool.rs:pool_thread}}
```

Worker and caller each write one variable and then read the other's:

```dot process
digraph {
  rankdir=LR;
  node [shape=box, fontname="monospace", fontsize=9, style="rounded,filled"];
  edge [fontname="sans-serif", fontsize=8];

  wake [label="epoch wait\n(futex park)", fillcolor="#f5f5f5"];
  inc [label="in_job++\n(SeqCst)", fillcolor="#f8d7da"];
  load [label="job_ptr.load\n(SeqCst)", fillcolor="#fff3cd"];
  call [label="if !null:\n(job.0)(idx)", fillcolor="#d4edda"];
  dec [label="in_job--\n(Release)", fillcolor="#f8d7da"];

  wake -> inc -> load -> call -> dec;
  dec -> wake [style=dashed, label="loop"];
}
```

The caller clears `job_ptr` and reads `in_job`. The worker increments
`in_job` and reads `job_ptr`. All four are `SeqCst`, so they have one
order: either the worker sees the cleared pointer, or the caller sees the
worker and waits. `Release` and `Acquire` allow both to miss each other,
and the worker would then use a stack frame that is gone.

## run_fold

```rust
{{#include ../../../../hylic/src/exec/variant/funnel/dispatch/mod.rs:run_fold}}
```

Creates per-fold state (store, arenas, root cell, view, context) and hands
it to `dispatch`.
The body expands the entry, walks the first root and help-loops until `root_cell.is_done()`.

## Scoped pool

`Pool::with(n, |pool| ...)` uses `std::thread::scope` — threads
are joined when the closure returns. No leaked threads, no lifetime
footguns.

[Executors](../guides/execution.md) shows the ways to give a run its pool.
Thread spawn/join cost is paid once per pool scope. Each `.run()`
allocates working memory fresh — only threads are shared.
