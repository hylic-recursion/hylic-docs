# Cycle detection

Detect cycles in a dependency graph. Cycle state lives in the
node type (ancestor set), not the fold — ψ decides where the
tree ends, φ just collects.

```rust
{{#include ../../../src/cookbook/cycle_detection.rs}}
```

Output:

```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__cycle_detection__tests__cycles.snap:5:}}
```
