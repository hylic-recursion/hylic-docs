# Benchmark results

> These numbers are preliminary, from a short run on three machines. A longer
> one is under way.

{{#include ../bench-results/matrix-duel.txt}}

{{#include ../bench-results/modsim-duel.txt}}

{{#include ../bench-results/overhead-duel.txt}}

These sentences and all tables come from the last run. Each suite runs on
several machines. Two runners are compared on each machine, so its speed
cancels out, and the margin is the 95 % confidence interval over the
machines. **Even** means that the difference is within it.

All parallel runners have the same number of threads. The funnel's calling
thread works along, so its pool has one less.

<link rel="stylesheet" href="../bench-results/bench-style.css">

## The default funnel against rayon

`Spec::default` against a recursion with `par_iter`, written by hand for the
same workload:

<div id="bench-matrix-duel">Loading...</div>

## Every preset

The fastest of a row has the star. `≈` marks what is within the margin of
error of it.

<div id="bench-matrix">Loading...</div>

## Comparing the presets

All values are relative to `real.rayon`. Toggle an axis to average over it,
or a workload to leave it out. `noop` starts excluded: its nodes do nothing,
so it only shows overhead.

<div id="bench-matrix-analysis">Loading...</div>

## Module simulation

A resolver for made-up modules, sparse or dense, with cheap (`fast`) or
expensive (`slow`) nodes.

<div id="bench-modsim-duel">Loading...</div>
<div id="bench-modsim">Loading...</div>

## Overhead

`Fused` against sequential recursions written by hand.

<div id="bench-overhead-duel">Loading...</div>
<div id="bench-overhead">Loading...</div>

<script>
async function loadBenchFragment(name) {
    const resp = await fetch('../bench-results/' + name + '.html');
    if (!resp.ok) throw new Error(name + '.html: HTTP ' + resp.status);
    const el = document.getElementById('bench-' + name);
    el.innerHTML = await resp.text();
    el.querySelectorAll('script').forEach(old => {
        const s = document.createElement('script');
        s.textContent = old.textContent;
        old.replaceWith(s);
    });
}
['matrix-duel', 'matrix', 'matrix-analysis', 'modsim-duel', 'modsim', 'overhead-duel', 'overhead'].forEach(loadBenchFragment);
</script>

## Workload scenarios

Each scenario is a `TreeSpec` (node count, branching factor)
and a `WorkSpec` (per-phase CPU burn amounts plus an optional
I/O spin-wait). `busy_work` is a loop of dependent
arithmetic, one copy for all runners; `spin_wait_us` is a wall-clock busy-wait.
The scenarios cover a *shape* space — shallow-wide, deep-narrow,
accumulate-heavy, finalize-heavy, I/O-bound, graph-discovery —
not any specific production workload.

```rust
{{#include ../../../../hylic-benchmark/benches/support/scenario.rs:scenario_catalog}}
```

```rust
{{#include ../../../../hylic-benchmark/benches/support/work.rs:work_spec}}
```

## Presets

```rust
{{#include ../../../../hylic-benchmark/benches/support/executor_set.rs:funnel_specs}}
```

See [Funnel policies](../funnel/policies.md) for the meaning of
each axis, the rationale, and guidance on selecting a preset.

## As text

<details>
<summary>Matrix</summary>

```
{{#include ../bench-results/matrix.txt}}
```

</details>

<details>
<summary>Module simulation</summary>

```
{{#include ../bench-results/modsim.txt}}
```

</details>

<details>
<summary>Overhead</summary>

```
{{#include ../bench-results/overhead.txt}}
```

</details>

## Running them

```bash
make -C hylic-benchmark bench-matrix     # or bench-modsim, bench-overhead
```

The published run is the workflow
[bench](https://github.com/hylic-recursion/hylic-docs/actions/workflows/bench.yml)
of this site's repository. The suites are in
[hylic-benchmark](https://github.com/hylic-recursion/hylic-benchmark). Before
a runner is timed, its result is compared with that of `Fused`.
