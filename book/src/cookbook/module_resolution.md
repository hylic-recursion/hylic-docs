# Module resolution

A module lists the names of those it needs. Each name is a seed that grows
into a module, or into an error if there is none. An error has no children,
and the resolution collects both.

[Seeds and entries](../concepts/seeds.md) explains `grown` and `run_from`.

```rust
{{#include ../../../src/cookbook/module_resolution.rs}}
```

Output:

```
{{#include ../../../src/cookbook/snapshots/hylic_docs__cookbook__module_resolution__tests__resolution.snap:5:}}
```
