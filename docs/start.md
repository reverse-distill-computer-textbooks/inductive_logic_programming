# Start here

Original companion to Nada Lavrač and Sašo Džeroski’s 1994 *Inductive Logic Programming: Techniques and Applications*. ILP learns rules whose variables can connect entities across relations. An example is learning when a build step needs rerunning from dependencies, changes and labeled rebuild decisions.

![Background facts and labels flow into the rule search](../diagrams/learning-loop.svg)

## Reading path

Chapters 1–3 cover the learning setting and inference techniques; Chapters 4–7 compare empirical systems and spaces of refinements. Chapters 8–10 examine imperfect data; Chapters 11–14 revisit applications and how to judge rules. Start with [the learning problem](01.md), then [refinement graphs](07.md) and [learning with imperfect data](08.md).

## Relational rules lab

The lab uses a shared-variable join to learn a small Horn-clause body for a synthetic build graph. A restricted clause language is part of the experiment: the learner can test candidates in that language but cannot infer an arbitrary recursive rule from finite labels. The separate oracle checks coverage and selection across tiny graphs.

- [Python implementation](../labs/relational_rules.py)
- [Rust implementation](../labs/relational_rules.rs)
- [Run instructions and scope](../labs/README.md)
