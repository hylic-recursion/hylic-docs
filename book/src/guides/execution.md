# Executors

`Fused` is recursion on the calling thread. It takes any pair, and its depth
is limited by the stack.

The funnel runs on a pool. The calling thread works along, so
`Spec::default(4)` is five threads at work. It doesn't recurse: a tree may be
as deep as memory allows.

```rust
{{#include ../../../src/docs_examples.rs:executors}}
```

A `Spec` is a small value. Used as an executor, it makes a pool for that run.
`session` keeps the pool for a closure, `attach` uses one that exists.
Starting threads costs more than a small run, so keep the pool when there are
many.

## Which one

The funnel pays off when a node has work to do. For a tree whose nodes only
add numbers, `Fused` is faster on any number of cores.

Its presets differ in how tasks are queued, when results are taken in and
when sleeping threads are woken. `Spec::default` is the one to start with;
[Policies and presets](../funnel/policies.md) has the others.

## A panic

A panic in either half reaches the caller of `run`, whichever thread it
happened on. Everything the run held is dropped. A pool that lost a thread
to it refuses further runs.

## Your own

An executor implements `forest`. The benchmarks compare with this one, on
rayon:

```rust
{{#include ../../../../hylic-benchmark/src/executor/rayon.rs:rayon}}
```
