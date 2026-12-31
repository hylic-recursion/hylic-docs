//! The samples of the book, each between its anchors.

use hylic::prelude::*;

// ANCHOR: dir
struct Dir {
    name: String,
    size: u64,
    children: Vec<Dir>,
}
// ANCHOR_END: dir

fn dir(name: &str, size: u64, children: Vec<Dir>) -> Dir {
    Dir {
        name: name.into(),
        size,
        children,
    }
}

// ANCHOR: functions
impl Dir {
    fn children(&self) -> &[Dir] {
        &self.children
    }
}

#[test]
fn functions() {
    let project = project();
    let size = (|d: &&Dir| d.size, |sum: &mut u64, child| *sum += child, |sum| sum);
    assert_eq!(hylo(Dir::children, size).run(&Fused, &project), 290);

    let nodes = (|_: &u64| 1, |sum: &mut u64, child| *sum += child, |sum| sum);
    assert_eq!(hylo(|n: u64| 0..n, nodes).run(&Fused, 3), 8);
}
// ANCHOR_END: functions

fn project() -> Dir {
    dir(
        "project",
        10,
        vec![dir("src", 200, vec![dir("bin", 50, vec![])]), dir("docs", 30, vec![])],
    )
}

#[test]
fn first() {
    let project = project();
    // ANCHOR: first
    let sizes = hylo(
        treeish_in(|d: &Dir| &d.children[..]),
        fold(|d: &&Dir| d.size, |sum: &mut u64, child: u64| *sum += child, |sum| sum),
    );
    assert_eq!(sizes.run(&Fused, &project), 290);
    assert_eq!(sizes.run(&funnel::Spec::default(4), &project), 290);
    // ANCHOR_END: first
}

#[test]
fn trees() {
    let project = project();
    // ANCHOR: trees
    // In memory. Nodes are references: Coalgebra<&Dir>.
    let _ = treeish_in(|d: &Dir| &d.children[..]);

    // Computed. Nodes are values: Coalgebra<u64>.
    let _ = treeish(|n: &u64| 0..*n);

    // In a table that the closure borrows. Nodes are indices.
    let table = [vec![1, 2], vec![], vec![]];
    let _ = treeish(|n: &usize| table[*n].iter().copied());

    // By calling back, where there is no list to return.
    let halves = treeish_visit(|n: &u64, f: &mut dyn FnMut(u64)| {
        if *n > 1 {
            f(n / 2);
            f(n - n / 2);
        }
    });
    assert_eq!(children(&halves, &5), [2, 3]);
    // ANCHOR_END: trees
    assert_eq!(project.name, "project");
}

// ANCHOR: struct_coalgebra
struct Halving;

impl Coalgebra<u64> for Halving {
    fn visit(&self, n: &u64, f: &mut dyn FnMut(u64)) {
        if *n > 1 {
            f(n / 2);
            f(n - n / 2);
        }
    }
}
// ANCHOR_END: struct_coalgebra

#[test]
fn folds() {
    let project = project();
    let graph = || treeish_in(|d: &Dir| &d.children[..]);
    // ANCHOR: heap_differs
    // The heap grows as a Vec, the result is one string.
    let listing = fold(
        |d: &&Dir| vec![d.name.clone()],
        |lines: &mut Vec<String>, child: String| lines.push(child.replace('\n', "\n  ")),
        |lines: Vec<String>| lines.join("\n  "),
    );
    let text = hylo(graph(), listing).run(&Fused, &project);
    assert_eq!(text, "project\n  src\n    bin\n  docs");
    // ANCHOR_END: heap_differs

    // ANCHOR: vec_fold
    let widest =
        vec_fold(|h: VecHeap<&Dir, usize>| h.childresults.len().max(h.childresults.into_iter().max().unwrap_or(0)));
    assert_eq!(hylo(graph(), widest).run(&Fused, &project), 2);
    // ANCHOR_END: vec_fold
    assert_eq!(hylo(Halving, count()).run(&Fused, 4), 7);
}

#[test]
fn lifts() {
    // ANCHOR: lift_chain
    let halves = || hylo(Halving, count());

    // Three results in one pass
    let ((nodes, levels), is_large) = halves().zip(depth()).zipmap(|(nodes, _)| *nodes > 10).run(&Fused, 8);
    assert_eq!((nodes, levels, is_large), (15, 4, true));

    // The same tree, cut
    assert_eq!(halves().filter(|n| *n > 1).run(&Fused, 8), 7);
    // ANCHOR_END: lift_chain

    // ANCHOR: own_lift
    /// Pairs each result with the size of what it was made from.
    fn with_count<N, G: Coalgebra<N>, A: Algebra<N>>(
        h: Hylo<N, G, A>,
    ) -> Hylo<N, G, impl Algebra<N, Out = (A::Out, usize)>> {
        h.zip(count())
    }
    assert_eq!(halves().lift(with_count).run(&Fused, 4), (7, 7));
    // ANCHOR_END: own_lift
}

// ANCHOR: own_algebra
/// Stops counting at a limit.
struct Limited<A>(A, usize);

impl<N, A: Algebra<N, Out = usize>> Algebra<N> for Limited<A> {
    type Heap = A::Heap;
    type Out = usize;
    fn init(&self, node: &N) -> A::Heap {
        self.0.init(node)
    }
    fn accumulate(&self, heap: &mut A::Heap, result: usize) {
        self.0.accumulate(heap, result)
    }
    fn finalize(&self, heap: A::Heap) -> usize {
        self.0.finalize(heap).min(self.1)
    }
}
// ANCHOR_END: own_algebra

#[test]
fn explained() {
    assert_eq!(hylo(Halving, Limited(count(), 5)).run(&Fused, 8), 5);
    // ANCHOR: explain
    let explained = hylo(Halving, count()).explain().run(&Fused, 3);

    assert_eq!(explained.out, 5);
    assert_eq!(explained.trace.node, Some(3));
    let steps: Vec<_> = explained.trace.steps.iter().map(|s| (s.result.out, s.heap)).collect();
    assert_eq!(steps, [(1, 2), (3, 5)]); // 1 for the half of 1, 3 for that of 2
    // ANCHOR_END: explain

    // ANCHOR: describe
    let lines = std::sync::Mutex::new(vec![]);
    let described = hylo(Halving, count()).describe(|trace| lines.lock().unwrap().push(trace.brief()));
    assert_eq!(described.run(&Fused, 2), 3);
    drop(described);
    assert_eq!(
        lines.into_inner().unwrap(),
        ["1 (0 children) => 1", "1 (0 children) => 1", "2 (2 children) => 3"]
    );
    // ANCHOR_END: describe
}

#[test]
fn seeds() {
    // ANCHOR: seeds
    let shelf = std::collections::HashMap::from([("app", "log net"), ("net", "log"), ("log", "")]);

    // seeds : N → [S], the names in a text. grow : S → N, the text of a name.
    let texts = grown(
        |text: &&str| text.split_whitespace().collect::<Vec<_>>(),
        |name: &str| shelf[name],
    );

    // It enters at names, and with a heap of its own.
    let loaded = hylo(texts, count()).run_from(&Fused, &["app", "log"][..], 0);
    assert_eq!(loaded, 5); // app, log, net, log; log
    // ANCHOR_END: seeds
}

#[test]
fn executors() {
    // ANCHOR: executors
    let halves = hylo(Halving, count());

    let sequential = halves.run(&Fused, 1000);

    // A pool for this run
    assert_eq!(halves.run(&funnel::Spec::default(4), 1000), sequential);

    // A pool for several runs
    funnel::Spec::default(4).session(|exec| {
        assert_eq!(halves.run(exec, 1000), sequential);
        assert_eq!(halves.run(exec, 1000), sequential);
    });

    // A pool for several policies
    funnel::Pool::with(4, |pool| {
        assert_eq!(halves.run(&funnel::Spec::default(4).attach(pool), 1000), sequential);
        assert_eq!(
            halves.run(&funnel::Spec::for_wide_light(4).attach(pool), 1000),
            sequential
        );
    });
    // ANCHOR_END: executors
}

#[test]
fn storage() {
    // ANCHOR: storage
    use std::sync::Arc;

    struct Report {
        lines: Hylo<u64, SharedTreeish<u64>, SharedFold<u64, usize, usize>>,
    }

    let report = Report {
        lines: hylo(
            Arc::new(Halving) as SharedTreeish<u64>,
            Arc::new(fold(|_: &u64| 1, |n: &mut usize, r: usize| *n += r, |n| n)),
        ),
    };
    assert_eq!(report.lines.run(&funnel::Spec::default(2), 4), 7);
    // ANCHOR_END: storage

    // ANCHOR: not_send
    let seen = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = hylo(Halving, count()).wrap_init(|n, init| {
        seen.set(seen.get() + 1);
        init(n)
    });
    counted.run(&Fused, 4);
    assert_eq!(seen.get(), 7);
    // counted.run(&funnel::Spec::default(2), 4): `Rc<Cell<i32>>` cannot be shared between threads
    // ANCHOR_END: not_send
}
