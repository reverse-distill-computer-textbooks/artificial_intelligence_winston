use std::cmp::Reverse;
use std::collections::BinaryHeap;

const EDGES: [(usize, usize); 6] = [(0,1),(0,2),(2,1),(1,3),(2,3),(1,2)];
const INF: u32 = 1_000_000_000;
type Graph = [Vec<(usize,u32)>;4];

fn astar(graph: &Graph, h: [u32;4], reopen: bool) -> u32 {
    let mut best = [0,INF,INF,INF];
    let mut closed = [false;4];
    let mut queue = BinaryHeap::from([Reverse((h[0],0,0))]);
    while let Some(Reverse((_,g,u))) = queue.pop() {
        if g != best[u] || (!reopen && closed[u]) { continue }
        if u == 3 { return g }
        closed[u] = true;
        for &(v,w) in &graph[u] {
            let candidate = g+w;
            if candidate < best[v] && (reopen || !closed[v]) {
                best[v] = candidate;
                queue.push(Reverse((candidate+h[v],candidate,v)));
            }
        }
    }
    INF
}

fn exact(graph: &Graph, u: usize, seen: u8) -> u32 {
    if u == 3 { return 0 }
    let seen = seen | (1 << u);
    graph[u].iter().filter(|&&(v,_)| (seen >> v & 1) == 0)
        .fold(INF, |best, &(v,w)| best.min(w + exact(graph,v,seen)))
}

fn make(weights: [u32;6]) -> Graph {
    let mut graph: Graph = Default::default();
    for ((u,v),w) in EDGES.into_iter().zip(weights) {
        if w > 0 { graph[u].push((v,w)); }
    }
    graph
}

fn main() {
    let graph = make([4,2,1,3,0,0]);
    let h = [0,0,4,0];
    assert!((0..4).all(|u| h[u] <= exact(&graph,u,0)));
    assert!(h[2] > 1+h[1]);
    assert_eq!((astar(&graph,h,true),astar(&graph,h,false)),(6,7));
    println!("reopen=6 closed_once=7");
    let mut count = 0;
    for bits in 0..4096 {
        let graph = make(std::array::from_fn(|j| (bits >> (2*j)) & 3));
        let distances: [u32;4] = std::array::from_fn(|u| exact(&graph,u,0));
        for mask in 0..8 {
            let h = std::array::from_fn(|u| if (mask >> u & 1) != 0 &&
                distances[u] < INF { distances[u] } else { 0 });
            assert_eq!(astar(&graph,h,true),distances[0]);
            count += 1;
        }
    }
    println!("oracle_matches={count}");
}
