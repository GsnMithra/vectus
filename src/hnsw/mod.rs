use rand::Rng;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

struct HNSWNode {
    id: usize,
    neighbors: Vec<usize>,
    level: usize,
}

struct HNSW {
    nodes: Vec<HNSWNode>,
    max_level: usize,
    ef_construction: usize,
    m: usize,
    m_max: usize,
    norm: f64,
    entry: Option<usize>,
}
