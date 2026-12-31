# Transformations

One computation, the cost of a task with all it depends on, and one change
after the other. Each is a function of its own and goes in with one method.

A `wrap_` function runs in place of a step and gets that step to call:

- `wrap_init`: `(&N, &dyn Fn(&N) -> H) -> H`
- `wrap_accumulate`: `(&mut H, R, &dyn Fn(&mut H, R))`
- `wrap_finalize`: `(H, &dyn Fn(H) -> R) -> R`

```rust
{{#include ../../../src/cookbook/transformations.rs}}
```

Outputs:

```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__visit_logger.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__skip_small.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__clamp_at.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__classify.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__only_costly.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__memoize.snap:5:}}
```
```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__transformations__tests__composed.snap:5:}}
```
