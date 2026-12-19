"""A typed inventory query with explicit SQL-like bag semantics, no SQL engine."""
from dataclasses import dataclass
from enum import IntEnum

class Kind(IntEnum):
    WASHER = 0
    BOLT = 1

@dataclass(frozen=True)
class CountInventory:
    kind: Kind
    zone: int

def evaluate(query: CountInventory, items, bins):
    selected = [key for key, kind in items if kind == query.kind]
    matching_bins = [key for key, zone in bins if zone == query.zone]
    return sum(left == right for left in selected for right in matching_bins)

def table(code):
    """All ordered tables of up to two rows over two binary columns."""
    if code == 0:
        return []
    if code <= 4:
        return [divmod(code - 1, 2)]
    left, right = divmod(code - 5, 4)
    return [divmod(left, 2), divmod(right, 2)]

if __name__ == "__main__":
    items = [(0, Kind.WASHER)] * 2
    bins = [(0, 1)] * 2
    assert evaluate(CountInventory(Kind.WASHER, 1), items, bins) == 4
    assert evaluate(CountInventory(Kind.WASHER, 0), items, bins) == 0
    total = 0
    count = 0
    for i in range(21):
        for j in range(21):
            items = table(i)
            bins = table(j)
            for kind in Kind:
                for zone in range(2):
                    actual = evaluate(CountInventory(kind, zone), items, bins)
                    # Independent oracle: aggregate each input, multiply per key.
                    expected = sum(items.count((key, kind)) * bins.count((key, zone))
                                   for key in range(2))
                    assert actual == expected
                    total += actual
                    count += 1
    print(f"duplicate_join=4 empty_selection=0 cases={count} total={total}")
