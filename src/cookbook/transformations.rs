//! Transformations: features as standalone functions that match the contract.
//!
//! One domain, one base fold, one base graph. Each feature is a named
//! function — it IS the concern, separated and reusable. Plugging it
//! in is a single method call on the existing construct.

#[cfg(test)]
mod tests {
    use hylic::prelude::*;
    use insta::assert_snapshot;
    use std::collections::HashMap;
    use std::sync::Mutex;

    // ── Domain ──────────────────────────────────────────────

    #[derive(Clone, Debug)]
    struct Task {
        name: String,
        cost_ms: u64,
        deps: Vec<String>,
    }

    struct Registry(HashMap<String, Task>);

    impl Registry {
        fn new(tasks: &[(&str, u64, &[&str])]) -> Self {
            Registry(
                tasks
                    .iter()
                    .map(|(name, cost, deps)| {
                        (
                            name.to_string(),
                            Task {
                                name: name.to_string(),
                                cost_ms: *cost,
                                deps: deps.iter().map(|d| d.to_string()).collect(),
                            },
                        )
                    })
                    .collect(),
            )
        }
        fn get(&self, name: &str) -> Option<&Task> {
            self.0.get(name)
        }
    }

    // ── Shared setup ────────────────────────────────────────

    fn tasks() -> Registry {
        Registry::new(&[
            ("app", 50, &["compile", "link"]),
            ("compile", 200, &["parse", "typecheck"]),
            ("parse", 100, &[]),
            ("typecheck", 300, &[]),
            ("link", 150, &[]),
        ])
    }

    impl Registry {
        fn deps<'r>(&'r self, task: &&'r Task) -> Vec<&'r Task> {
            task.deps.iter().filter_map(|d| self.get(d)).collect()
        }

        /// The cost of a task with all it depends on.
        fn cost(&self) -> Hylo<&Task, impl Coalgebra<&Task>, impl Algebra<&Task, Heap = u64, Out = u64>> {
            hylo(
                treeish(|task: &&Task| self.deps(task)),
                fold(
                    |t: &&Task| t.cost_ms,
                    |heap: &mut u64, child: u64| *heap += child,
                    |heap| heap,
                ),
            )
        }

        fn app(&self) -> &Task {
            self.get("app").unwrap()
        }
    }

    // ── Fold phase wrappers ─────────────────────────────────
    //
    //   wrap_init:       (&N, &dyn Fn(&N) -> H) -> H
    //   wrap_accumulate: (&mut H, R, &dyn Fn(&mut H, R))
    //   wrap_finalize:   (H, &dyn Fn(H) -> R) -> R

    /// Logs each task before its dependencies.
    fn visit_logger<'r>(sink: &Mutex<Vec<String>>) -> impl Fn(&&'r Task, &dyn Fn(&&'r Task) -> u64) -> u64 {
        move |task: &&'r Task, init: &dyn Fn(&&'r Task) -> u64| {
            sink.lock().unwrap().push(task.name.clone());
            init(task)
        }
    }

    type Accumulate<'a> = dyn Fn(&mut u64, u64) + 'a;

    /// Leaves out what comes to less than `threshold`.
    fn skip_small_children(threshold: u64) -> impl Fn(&mut u64, u64, &Accumulate<'_>) {
        move |heap: &mut u64, child: u64, accumulate: &Accumulate<'_>| {
            if child >= threshold {
                accumulate(heap, child);
            }
        }
    }

    fn clamp_at(max: u64) -> impl Fn(u64, &dyn Fn(u64) -> u64) -> u64 {
        move |heap: u64, finalize: &dyn Fn(u64) -> u64| finalize(heap).min(max)
    }

    /// For `zipmap`: R → (R, X)
    fn classify(total: &u64) -> &'static str {
        match *total {
            t if t >= 500 => "critical",
            t if t >= 200 => "heavy",
            _ => "light",
        }
    }

    // ── Tests ───────────────────────────────────────────────

    #[test]
    fn test_visit_logger() {
        let (tasks, visited) = (tasks(), Mutex::default());
        let total = tasks.cost().wrap_init(visit_logger(&visited)).run(&Fused, tasks.app());
        let names = visited.into_inner().unwrap();
        assert_eq!(total, 800);
        assert_snapshot!("visit_logger", format!("total={total}, visited: {}", names.join(" → ")));
    }

    #[test]
    fn test_skip_small_children() {
        let tasks = tasks();
        let total = tasks
            .cost()
            .wrap_accumulate(skip_small_children(200))
            .run(&Fused, tasks.app());
        // app(50) + compile(200+typecheck 300) = 550; parse(100) and link(150) skipped
        assert_eq!(total, 550);
        assert_snapshot!("skip_small", format!("total={total} (small children skipped)"));
    }

    #[test]
    fn test_clamp_at() {
        let tasks = tasks();
        let total = tasks.cost().wrap_finalize(clamp_at(500)).run(&Fused, tasks.app());
        // compile=min(600,500)=500, link=150, app=min(50+500+150,500)=500
        assert_eq!(total, 500);
        assert_snapshot!("clamp_at", format!("total={total} (clamped at 500)"));
    }

    #[test]
    fn test_classify() {
        let tasks = tasks();
        let (total, category) = tasks.cost().zipmap(classify).run(&Fused, tasks.app());
        assert_eq!(total, 800);
        assert_eq!(category, "critical");
        assert_snapshot!("classify", format!("total={total}, category={category}"));
    }

    #[test]
    fn test_only_costly_deps() {
        let tasks = tasks();
        let total = tasks.cost().filter(|t| t.cost_ms >= 150).run(&Fused, tasks.app());
        // parse(100) pruned: app(50)+compile(200)+typecheck(300)+link(150) = 700
        assert_eq!(total, 700);
        assert_snapshot!("only_costly", format!("total={total} (deps with cost < 150 pruned)"));
    }

    #[test]
    fn test_memoize_diamond() {
        let tasks = Registry::new(&[
            ("app", 10, &["compile", "link"]),
            ("compile", 50, &["stdlib"]),
            ("link", 30, &["stdlib"]),
            ("stdlib", 200, &[]),
        ]);
        let visits = Mutex::new(0);
        let counted = || {
            tasks.cost().wrap_visit(|task, f, visit| {
                *visits.lock().unwrap() += 1;
                visit(task, f)
            })
        };

        let total = counted().run(&Fused, tasks.app());
        let raw_visits = std::mem::take(&mut *visits.lock().unwrap());
        let total_memo = counted().memoize_by(|t| t.name.clone()).run(&Fused, tasks.app());
        let memo_visits = *visits.lock().unwrap();

        assert_eq!((total, raw_visits), (490, 5));
        assert_eq!((total_memo, memo_visits), (490, 4));
        assert_snapshot!(
            "memoize",
            format!("raw: total={total} visits={raw_visits}, memo: total={total_memo} visits={memo_visits}")
        );
    }

    #[test]
    fn test_composed_pipeline() {
        let (tasks, visited) = (tasks(), Mutex::default());
        let (total, category) = tasks
            .cost()
            .wrap_init(visit_logger(&visited))
            .wrap_finalize(clamp_at(500))
            .zipmap(classify)
            .run(&Fused, tasks.app());
        let names = visited.into_inner().unwrap();
        assert_eq!(total, 500);
        assert_eq!(category, "critical");
        assert_snapshot!(
            "composed",
            format!("total={total} [{category}], visited: {}", names.join(" → "))
        );
    }
}
