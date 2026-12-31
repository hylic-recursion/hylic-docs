# hylic-docs

The source of the [hylic book](https://hylic-recursion.github.io/hylic-docs/). A push to `master` publishes it.

The samples come from `src/docs_examples.rs`, `src/cookbook/`, [`hylic`](https://github.com/hylic-recursion/hylic) and [`hylic-benchmark`](https://github.com/hylic-recursion/hylic-benchmark). `cargo test` runs those of this repository.

```bash
make hylic-docs-build    # target/book, with hylic and hylic-benchmark beside this directory
make hylic-docs-serve    # http://localhost:8321
```

It takes `mdbook`, `mdbook-graphviz` and Graphviz.

The workflow [bench](.github/workflows/bench.yml) runs the benchmarks on GitHub's machines and pushes their report to a branch.

## License

Licensed under the [MIT License](./LICENSE).
