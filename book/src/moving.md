# Moving from 0.8

0.9 has the same ideas with fewer parts. The three domains are gone, and with
them `hylic-pipeline`: its chains are methods of `Hylo`. The compiler finds
each place that has to change.

| 0.8 | 0.9 |
|---|---|
| `FUSED.run(&fold, &graph, &root)` | `hylo(graph, fold).run(&Fused, root)` |
| `exec(funnel::Spec::default(4)).run(…)` | `….run(&funnel::Spec::default(4), root)` |
| `\|heap, child: &R\|` | `\|heap, child: R\|` |
| `\|heap: &H\|` in finalize | `\|heap: H\|` |
| `treeish_from(\|d: &Dir\| d.children.as_slice())` | `treeish_in(\|d: &Dir\| &d.children[..])`, with nodes of `&Dir` |
| `cb: &mut dyn FnMut(&N)`, `cb(&n)` | `f: &mut dyn FnMut(N)`, `f(n)` |
| `fold(…)` and `treeish(…)` as arguments of `hylo` | the same, or the plain closures |
| `Fold<N, H, R>` as a field | `SharedFold<N, H, R>` |
| `Treeish<N>` as a field | `SharedTreeish<N>` |
| `fold.product(&other)` | `.zip(other)` |
| `map_r_bi`, `map_n_bi` | `iso`, `map_n` |
| `memoize_treeish_by(&graph, key)` | `.memoize_by(key)` |
| `TreeishPipeline::new(graph, &fold)` | `hylo(graph, fold)` |
| `SeedPipeline::new(grow, seeds, &fold)` | `hylo(grown(seeds, grow), fold)` |
| `.run_from_slice(&exec, &seeds, heap)` | `.run_from(&exec, &seeds[..], heap)` |
| `.lift()` before a chain of sugars | not needed |
| `explained.orig_result`, `.heap.transitions` | `explained.out`, `.trace.steps` |
| `SeedNode<N>` in a trace | `Option<N>`; the entry is `None` |
| `PerWorkerSpec { deque_capacity }` | `PerWorkerSpec` |

Values are used once now, so most `clone()` calls in folds can go. A fold
that builds a tree moves its children in.

Closures may borrow, on the funnel as well. A clone that was there to make a
closure `'static` can go too.

`hylic-pipeline` stays on crates.io at 0.8, for hylic 0.8.
