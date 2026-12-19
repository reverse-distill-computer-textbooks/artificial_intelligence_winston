# Appendix: Relational Databases

## A.1 Records and tables

Model books and shelf assignments as rows with typed attributes, using a stable key rather than a display name.

## A.2 Updating data

Keep equality of keys and referential checks within the same transaction when moving an item.

## A.3 Finding data

Selection keeps matching rows; projection keeps chosen columns. In SQL, ask for DISTINCT explicitly when set semantics matter.

## A.4 Combining data

Join an inventory row to shelves by shelf_id; joining on nonunique display names may duplicate counts.

## A.5 Takeaway

Write down the intended grain before joining or aggregating.

## Check your reasoning

**Why use a left join for a missing-assignment report?** It preserves inventory rows without a matching shelf rather than silently discarding them.

[Try the typed inventory join](start.md#inventory-query-lab).
