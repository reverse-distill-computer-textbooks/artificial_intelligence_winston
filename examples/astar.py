"""Reopening A* on four-node positive-weight graphs."""
from heapq import heappop, heappush
from itertools import product

EDGES = [(0,1),(0,2),(2,1),(1,3),(2,3),(1,2)]
INF = 10**9

def astar(graph, h, reopen=True):
    best = [0, INF, INF, INF]
    closed = set()
    queue = [(h[0], 0, 0)]
    while queue:
        _, g, u = heappop(queue)
        if g != best[u] or (not reopen and u in closed):
            continue
        if u == 3:
            return g
        closed.add(u)
        for v, w in graph[u]:
            candidate = g + w
            if candidate < best[v] and (reopen or v not in closed):
                best[v] = candidate
                heappush(queue, (candidate + h[v], candidate, v))
    return INF

def exact(graph, u, seen=0):
    if u == 3:
        return 0
    seen |= 1 << u
    return min([INF] + [w + exact(graph,v,seen) for v,w in graph[u]
                        if not (seen >> v & 1)])

def make(weights):
    graph = [[] for _ in range(4)]
    for (u,v),w in zip(EDGES, weights):
        if w:
            graph[u].append((v,w))
    return graph

def main():
    graph = make([4,2,1,3,0,0])
    h = [0,0,4,0]
    assert all(h[u] <= exact(graph,u) for u in range(4))
    assert h[2] > 1 + h[1]
    assert (astar(graph,h), astar(graph,h,False)) == (6,7)
    print("reopen=6 closed_once=7")
    count = 0
    for weights in product(range(4), repeat=6):
        graph = make(weights)
        distances = [exact(graph,u) for u in range(4)]
        for mask in range(8):
            h = [distances[u] if mask >> u & 1 and distances[u] < INF
                 else 0 for u in range(4)]
            assert astar(graph,h) == distances[0], (weights, h)
            count += 1
    print(f"oracle_matches={count}")

if __name__ == "__main__":
    main()
