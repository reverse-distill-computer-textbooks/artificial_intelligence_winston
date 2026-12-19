# Start here

Study how a representation, a search policy, and evidence combine to make a system's behavior predictable. This guide follows Patrick Henry Winston’s **1992 third edition**. It is a documented substitute for the 1977 first edition, not a crosswalk.

![Representation, inference, and evidence form a testable loop.](../diagrams/reasoning-loop.svg)

## Choose a reading path

- If you implement a solver, start with [search](05.md), then [constraints](12.md) and [planning](15.md). Compare what each algorithm assumes about the task model.
- If you build a learner, start with [identification trees](21.md), then [training neural networks](22.md). Ask how to detect memorization before comparing hold-out scores.
- If you build interfaces, read [language constraints](28.md), then [query interpretation](29.md) and the [database appendix](app-a.md). A narrower executable grammar can be stronger engineering than a broad grammar with undefined meaning.

## A-star lab

Run the [Python A* example](../examples/astar.py) and [Rust A* example](../examples/astar.rs). A better path arrives after an expansion; reopening matters even with an admissible heuristic. [Lab commands and tests](../examples/README.md).

## Inventory query lab

Run the [Python query example](../examples/inventory.py) and [Rust query example](../examples/inventory.rs). A closed query representation separates parsing from execution and makes duplicate handling observable.

## What counts as evidence?

A trace tells you why the program made one choice. An independent oracle checks the result on a bounded domain. Neither alone establishes usefulness on real data. Preserve both and state the model assumptions.

[Edition and source notes](references.md) · [Complete chapter index](../CHAPTERS.md)
