# Learning a bounded dependency rule

```sh
python3 labs/relational_rules.py
rustc --edition=2021 -D warnings labs/relational_rules.rs -o /tmp/relational_rules
/tmp/relational_rules
```

Given three artifacts, background knowledge is a directed dependency relation and a set of changed artifacts. Positives must be derived, and negatives must not be derived. Unlabeled artifacts impose neither requirement. A hand-written language bias permits three clauses: all artifacts, a changed dependency one edge away, and a changed dependency exactly two edges away. Existential witnesses are found by a preimage (the nodes with an edge to the given set). The two relational clauses are alternative refinements of the all-artifacts clause, not successive specializations of each other: a two-edge witness does not imply a one-edge witness.

Select the first consistent clause, or report no clause in this finite hypothesis space. On 0 → 1 → 2, with only 2 changed, target 0 positive and the other two negative, only the two-edge clause fits. Cycles and self-edges are allowed in test fixtures, and the semantics count walks, not necessarily simple paths. This is exact-length relational learning, not a practical rebuild algorithm or full ILP system.

Each language checks coverage against an independently evaluated explicit witness oracle and checks the selected clause against exhaustive satisfaction of the labels. The sweep covers 512 graphs × 8 change sets × 27 labelings = 110,592 cases. A different bias could include zero-hop changes, disjunctions, or recursive reachability; these are deliberately excluded.
