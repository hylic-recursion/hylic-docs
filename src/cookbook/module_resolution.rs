//! Minified module resolution — the pattern that motivated hylic.
//! Demonstrates: `grown` for lazy dependency discovery,
//! error handling via Either, and seeds_for_fallible.

#[cfg(test)]
mod tests {
    use either::Either;
    use std::collections::HashMap;

    use hylic::prelude::*;
    use insta::assert_snapshot;

    /// A module has a name and declares dependencies on other modules.
    #[derive(Clone, Debug)]
    struct Module {
        name: String,
        deps: Vec<String>,
    }

    /// A module registry: maps names to module definitions.
    struct Registry(HashMap<String, Module>);

    impl Registry {
        fn new(modules: &[(&str, &[&str])]) -> Self {
            Registry(
                modules
                    .iter()
                    .map(|(name, deps)| {
                        (
                            name.to_string(),
                            Module {
                                name: name.to_string(),
                                deps: deps.iter().map(|s| s.to_string()).collect(),
                            },
                        )
                    })
                    .collect(),
            )
        }
    }

    /// Error when a module can't be found.
    #[derive(Clone, Debug)]
    struct ResolveError(String);

    /// Resolution result: either an error or a list of resolved module names.
    #[derive(Clone, Debug)]
    struct Resolved {
        modules: Vec<String>,
        errors: Vec<String>,
    }

    #[test]
    fn resolve_modules() {
        let registry = Registry::new(&[
            ("app", &["logging", "config", "ghost"]),
            ("logging", &["utils"]),
            ("config", &["utils"]),
            ("utils", &[]),
            // "ghost" is not in the registry — will produce an error
        ]);

        // seeds : N → [S]. An error has none.
        let seeds = seeds_for_fallible(|module: &Module| module.deps.clone());

        // grow : S → N
        let grow = |name: String| match registry.0.get(&name) {
            Some(module) => Either::Right(module.clone()),
            None => Either::Left(ResolveError(format!("not found: {name}"))),
        };

        let collect = fold(
            |node: &Either<ResolveError, Module>| match node {
                Either::Right(m) => Resolved {
                    modules: vec![m.name.clone()],
                    errors: vec![],
                },
                Either::Left(e) => Resolved {
                    modules: vec![],
                    errors: vec![e.0.clone()],
                },
            },
            |heap: &mut Resolved, child: Resolved| {
                heap.modules.extend(child.modules);
                heap.errors.extend(child.errors);
            },
            |heap| heap,
        );

        // The run enters at a list of names, with an empty heap.
        let nothing = Resolved {
            modules: vec![],
            errors: vec![],
        };
        let result = hylo(grown(seeds, grow), collect).run_from(&Fused, &["app".to_string()][..], nothing);

        assert!(result.modules.contains(&"utils".to_string()));
        assert!(result.modules.contains(&"app".to_string()));
        assert!(result.errors.contains(&"not found: ghost".to_string()));

        assert_snapshot!(
            "resolution",
            format!(
                "resolved: [{}], errors: [{}]",
                result.modules.join(", "),
                result.errors.join(", "),
            )
        );
    }
}
