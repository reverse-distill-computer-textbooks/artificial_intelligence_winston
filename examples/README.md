# Chapter 5 lab: A* must sometimes reopen a node

The four nodes are a start (0), a goal (3), and two intermediate
waypoints. An edge weight is a positive travel cost, and a zero
in the fixture list means no edge. The priority is `g+h`, with
`g` and then node number as deterministic tie breakers.

Run the matching models:

```sh
python3 astar.py > python.out
rustc --edition=2021 -D warnings astar.rs -o /tmp/winston-astar
/tmp/winston-astar > rust.out
diff -u python.out rust.out
```

The first fixture sets h = [0, 0, 4, 0]. This never overestimates a
remaining distance, but it violates consistency across 2 → 1:
4 > 1 + 0. A* expands node 1 at cost 4 before expanding node 2,
then finds a better route to node 1 at cost 3. Reopening returns
6; freezing the first expansion incorrectly returns 7.

The oracle explores all simple paths with a visited-bit mask.
Positive weights ensure that removing a cycle strictly improves
a path. The test enumerates 4^6 edge settings and eight heuristic
masks per setting (32,768 cases), including unreachable goals.
A mask chooses either zero or the exact remaining cost for each
non-goal node; it may therefore introduce an inconsistency, but
it cannot introduce an overestimate. These tests compare costs,
not search order or claims about runtime on larger graphs.

## Chapter 29 and appendix: counting joined inventory rows

The query is a typed `CountInventory(kind, zone)` record, not free-form
text. Select item rows by kind and bin rows by zone, join by bin key,
then count the joined rows. Each matching pair contributes once, so
two identical items joined to two identical bin records produce four
rows. An empty selection produces zero. If the project needs a count of
physical items instead, require unique bin keys or explicitly deduplicate
with a well-defined item identity before counting.

```sh
python3 inventory.py > /tmp/winston-inventory-python.out
rustc --edition=2021 -D warnings inventory.rs -o /tmp/winston-inventory
/tmp/winston-inventory > /tmp/winston-inventory-rust.out
diff -u /tmp/winston-inventory-python.out /tmp/winston-inventory-rust.out
```

The fixture generator enumerates 21 ordered input tables per side:
the empty table, four singleton tables, and 16 two-row tables. Each pair
is tested for all four queries, against an independent oracle that
multiplies per-key frequencies rather than enumerating joined pairs.
