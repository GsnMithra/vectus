use rand::Rng;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub struct HNSWNode {
    id: usize,
    neighbors: Vec<usize>,
    level: usize,
}

impl HNSWNode {
    pub fn new(id: usize, level: usize) -> HNSWNode {
        dbg!(level);

        HNSWNode {
            id,
            level,
            neighbors: Vec::new(),
        }
    }
}

pub struct HNSW {
    nodes: Vec<HNSWNode>,
    max_level: usize,
    ef_construction: usize,
    m: usize,
    m_max: usize,
    pub norm: f64,
    entry: Option<usize>,
    sz: usize,
}

pub struct HNSWInitializer {
    pub max_level: usize,
    pub ef_construction: usize,
    pub m: usize,
    pub m_max: usize,
    pub norm: f64,
    pub entry: Option<usize>,
}

impl HNSW {
    pub fn len(&self) -> usize {
        self.sz
    }

    pub fn new(hnsw_init: HNSWInitializer) -> HNSW {
        HNSW {
            nodes: Vec::new(),
            max_level: hnsw_init.max_level,
            ef_construction: hnsw_init.ef_construction,
            m: hnsw_init.m,
            m_max: hnsw_init.m_max,
            norm: hnsw_init.norm,
            entry: hnsw_init.entry,
            sz: 0,
        }
    }

    pub fn random_level(&self) -> usize {
        let mut rng = rand::thread_rng();
        let random: f64 = rng.gen_range(0.0..1.0);
        (-random.ln() * self.norm).floor() as usize
    }

    pub fn insert(&mut self, node: HNSWNode) {
        if self.sz == 0 {
            self.entry = Some(node.id);
            self.nodes.push(node);
            self.sz += 1;
            return;
        }

        let mut curr = self.entry.unwrap();
        let mut level = self.nodes[curr].level;
    }

    pub fn search(&self, node: HNSWNode) -> Vec<usize> {
        vec![]
    }
}
