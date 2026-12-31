//! Parallel execution: Fused vs Funnel over flat data.
//! Demonstrates: adjacency-list graph, identical results across
//! policies, session scope, explicit pool attach.

#[cfg(test)]
mod tests {
    use hylic::prelude::*;
    use insta::assert_snapshot;

    /// Build a tree as a flat adjacency list + value array.
    /// Node 0 is the root with 6 children; each child has 3 leaves.
    fn build_tree() -> (Vec<Vec<usize>>, Vec<u64>) {
        let mut adj: Vec<Vec<usize>> = Vec::new();
        let mut vals: Vec<u64> = Vec::new();

        // root (node 0)
        adj.push((1..=6).collect());
        vals.push(1);

        // 6 branches (nodes 1-6), each with 3 leaves
        let mut next_leaf = 7;
        for i in 0..6 {
            let children: Vec<usize> = (next_leaf..next_leaf + 3).collect();
            adj.push(children);
            vals.push(i as u64 * 10);
            next_leaf += 3;
        }

        // 18 leaves (nodes 7-24)
        for i in 0..6 {
            for j in 0..3u64 {
                adj.push(vec![]);
                vals.push(i as u64 * 10 + j);
            }
        }

        (adj, vals)
    }

    #[test]
    fn parallel_strategies() {
        let (adj, vals) = build_tree();

        // Nodes are indices, and both sides borrow the tables.
        let sum = hylo(
            treeish(|n: &usize| adj[*n].iter().copied()),
            fold(
                |n: &usize| vals[*n],
                |heap: &mut u64, child: u64| *heap += child,
                |heap| heap,
            ),
        );
        let expected = sum.run(&Fused, 0);

        // A pool for one run
        assert_eq!(sum.run(&funnel::Spec::default(4), 0), expected);
        assert_eq!(sum.run(&funnel::Spec::for_wide_light(4), 0), expected);

        // A pool for several
        funnel::Spec::default(4).session(|s| {
            assert_eq!(sum.run(s, 0), expected);
            assert_eq!(sum.run(s, 0), expected);
        });

        // A pool for several policies
        funnel::Pool::with(4, |pool| {
            assert_eq!(sum.run(&funnel::Spec::default(4).attach(pool), 0), expected);
            assert_eq!(sum.run(&funnel::Spec::for_wide_light(4).attach(pool), 0), expected);
        });

        assert_snapshot!(
            "parallel",
            format!("sum = {expected}, verified: fused, funnel(one-shot), funnel(wide), session, attach")
        );
    }
}
