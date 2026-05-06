# Benchmark results

Wall-clock means from criterion across four harnesses. **Overhead**
pits `Fused` against handrolled single-threaded recursions to measure
framework cost. **Matrix** runs `Funnel` across its 16 policy variants
alongside Rayon and a scoped pool, all parallel, on 14 workload
scenarios. **Module simulation** runs a synthetic dependency-graph
resolver. **Quick** is a development-iteration subset of the Matrix
grid.

<link rel="stylesheet" href="../bench-results/bench-style.css">

## Interactive: Funnel axes viewer

A per-cell view of the Matrix data, all values normalised to the
`real.rayon` baseline (positive = slower than rayon, negative =
faster). Three axis toggles fold groups of `Funnel` variants
together; per-workload toggles include or exclude each scenario
from the aggregated summaries. `noop` is excluded by default —
the cell takes sub-millisecond and percentage deltas distort
relative to scenarios with non-trivial work.

Toggle a scenario off if its shape is not representative of the
workload you care about; toggle a policy axis to marginalise it
and see how the other two co-vary. The panels below the table
recompute as the selection changes: per-axis mean deviation,
pairwise axis interaction effects, and per-workload best/worst
`Funnel` preset.

<div id="bench-matrix-analysis">Loading...</div>

## Matrix

Sixteen `Funnel` policy variants × 14 workload scenarios, plus
handrolled Rayon and a scoped-pool baseline. Each cell shows the
wall-clock mean and the `+X%` deviation from the row's fastest
entry; the row winner is marked `(best)`.

```
make -C hylic-benchmark bench-matrix
```

<div id="bench-matrix">Loading...</div>

## Module simulation

A synthetic dependency-graph resolver: eight workloads on two
axes, sparse vs dense graph and fast vs slow per-node work. The
`_fast` rows isolate scheduling cost; the `_slow` rows let
per-node work dominate so runners converge.

```
make -C hylic-benchmark bench-modsim
```

<div id="bench-modsim">Loading...</div>

## Overhead

Sequential framework cost: `Fused` against a handrolled
`fn rec(n) -> R { … }` over the same workloads, plus a few
parallel runners (`real.rayon`, `hylic-rayon`) for cross-reference.
`hylic-rayon` versus `real.rayon` is the apples-to-apples pair
for the parallel framework tax.

```
make -C hylic-benchmark bench-overhead
```

<div id="bench-overhead">Loading...</div>

## Quick

A subset for development iteration: five runners (`real.rayon`
plus four `Funnel` presets covering the queue × accumulation
axes), nine workloads chosen for variation. The `-ab` form runs
the same bench across multiple git revisions of `hylic` and
archives results with a timestamp.

```
make bench-quick-light
```

<div id="bench-quick">Loading...</div>

<script>
// Bench fragments are committed to hylic-docs/book/src/bench-results/
// and copied to /bench-results/ at build time. Missing or failed loads
// surface in the browser console; we do not silently degrade.
async function loadBenchFragment(id, file) {
    const resp = await fetch('../bench-results/' + file);
    if (!resp.ok) throw new Error('bench-results/' + file + ': HTTP ' + resp.status);
    document.getElementById(id).innerHTML = await resp.text();
}
loadBenchFragment('bench-quick',    'quick.html');
loadBenchFragment('bench-overhead', 'overhead.html');
loadBenchFragment('bench-matrix',   'matrix.html');
loadBenchFragment('bench-modsim',   'modsim.html');

(async function() {
    const resp = await fetch('../bench-results/matrix-analysis.html');
    if (!resp.ok) throw new Error('bench-results/matrix-analysis.html: HTTP ' + resp.status);
    const el = document.getElementById('bench-matrix-analysis');
    el.innerHTML = await resp.text();
    el.querySelectorAll('script').forEach(old => {
        const s = document.createElement('script');
        s.textContent = old.textContent;
        old.replaceWith(s);
    });
})();
</script>

## What the numbers say

`Fused` lands close to the handrolled sequential baselines —
within compiler-noise margins on the Overhead rows rather than
integer multiples — so the closure-based fold/treeish surface is
not paying for itself in single-threaded performance. On the
parallel side, no single `Funnel` preset wins across the Matrix:
shallow-wide workloads tend to favour shared queues with arrival
delivery, deep-narrow workloads tend to favour per-worker deques
with finalize-buffering, and the wake axis can move a row by
itself. The viewer above is the practical way to find the preset
for a particular workload shape; the row-by-row reading of the
Matrix table is the same information without the marginalisation
tools.

The Module-simulation harness picks at the same trade in a more
focused frame: the `_fast` rows show what scheduling decides when
per-node work is cheap (the dependency-resolver case); the
`_slow` rows show that scheduling stops mattering once the work
itself dominates.

The implementation that produces these properties — policies as
generic parameters on `Funnel<P>` so each preset compiles to its
own walk, defunctionalised continuations in scoped arenas, no
per-step heap traffic — is documented in the
[Funnel deep-dive](../funnel/overview.md). The numbers above are
observations of the result, not derivations of the design.

## Workload scenarios

Each scenario is a `TreeSpec` (node count, branching factor)
and a `WorkSpec` (per-phase CPU burn amounts plus an optional
I/O spin-wait). `busy_work` is a deterministic `u64` LCG loop
inside `black_box`; `spin_wait_us` is a wall-clock busy-wait.
The scenarios cover a *shape* space — shallow-wide, deep-narrow,
accumulate-heavy, finalize-heavy, I/O-bound, graph-discovery —
not any specific production workload.

```rust
{{#include ../../../../hylic-benchmark/benches/support/scenario.rs:scenario_catalog}}
```

```rust
{{#include ../../../../hylic-benchmark/benches/support/work.rs:work_spec}}
```

## Funnel policy variants

```rust
{{#include ../../../../hylic-benchmark/benches/support/executor_set.rs:funnel_specs}}
```

See [Funnel policies](../funnel/policies.md) for the meaning of
each axis, the rationale, and guidance on selecting a preset.

## Text tables

<details>
<summary>Overhead</summary>

```
{{#include ../bench-results/overhead.txt}}
```

</details>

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
<summary>Quick</summary>

```
{{#include ../bench-results/quick.txt}}
```

</details>

## Benchmark source

<details>
<summary>Overhead harness</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/bench_overhead.rs}}
```

</details>

<details>
<summary>Matrix harness</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/bench_matrix.rs}}
```

</details>

<details>
<summary>Module simulation harness</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/bench_modsim.rs}}
```

</details>

<details>
<summary>Runner matrix construction</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/support/runners.rs}}
```

</details>

<details>
<summary>Handrolled baselines</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/support/baselines.rs}}
```

</details>

<details>
<summary>Funnel policy specs</summary>

```rust
{{#include ../../../../hylic-benchmark/benches/support/executor_set.rs}}
```

</details>

## Correctness

Performance numbers are uninformative without correctness. The
`Funnel` executor has a unit and integration suite under
`hylic/src/exec/variant/funnel/tests/` covering the API, parity
with the `Fused` baseline, and deterministic results across all
policy variants. An interleaving stress harness in
`tests/interleaving.rs` and `tests/stress.rs` exercises the
scheduler under aggressive steal patterns. Every benchmark
harness asserts that the computed `R` matches a reference `Fused`
run (`PreparedScenario::expected`) before timing begins; a
policy variant producing a faster-but-incorrect answer would
never reach the tables above.
