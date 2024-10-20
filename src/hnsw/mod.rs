use ndarray::Array1;
use rand::Rng;
use std::cmp::Ordering;

#[derive(Debug)]
pub struct HNSWNode {
    id: usize,
    neighbors: Vec<usize>,
    level: usize,
    embedding: Array1<f64>,
}

impl HNSWNode {
    pub fn new(embedding: Array1<f64>, id: usize, level: usize) -> HNSWNode {
        HNSWNode {
            id,
            level,
            neighbors: Vec::new(),
            embedding,
        }
    }
}

pub struct HNSW {
    nodes: Vec<HNSWNode>,
    max_level: usize,
    ef_construction: usize,
    m: usize,
    m_max: usize,
    pub(crate) norm: f64,
    entry: Option<usize>,
}

#[derive(Default)]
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
        self.nodes.len()
    }

    pub(crate) fn new(hnsw_init: HNSWInitializer) -> HNSW {
        HNSW {
            nodes: Vec::new(),
            max_level: hnsw_init.max_level,
            ef_construction: hnsw_init.ef_construction,
            m: hnsw_init.m,
            m_max: hnsw_init.m_max,
            norm: hnsw_init.norm,
            entry: hnsw_init.entry,
        }
    }

    pub fn random_level(&self) -> usize {
        let mut rng = rand::thread_rng();
        let random: f64 = rng.gen_range(0.0..1.0);
        (-random.ln() * self.norm).floor() as usize
    }

    fn set_entry(&mut self, entry: usize) {
        self.entry = Some(entry);
    }

    fn get_entry(&self) -> usize {
        self.entry.unwrap()
    }

    pub fn insert(&mut self, mut node: HNSWNode) {}

    pub fn search(&self, node: HNSWNode) -> Vec<usize> {}
}
