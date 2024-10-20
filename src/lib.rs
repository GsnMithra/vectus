#![allow(unused)]
use ndarray::{Array1, Array2};
use std::env;

pub mod document;
pub(crate) mod hnsw;
pub mod model;

use document::{DocBuilder, Document};
use hnsw::HNSW;
use model::{Model, ModelType};

pub enum StorageType {
    InMemory,
    Persistent,
}

pub struct Vectus {
    pub model: Model,
    pub embeddings: Array2<f64>,
    storage_type: StorageType,
    hnsw: HNSW,
}

impl Vectus {
    pub fn new(model_name: ModelType, storage_type: StorageType) -> Self {
        let model = Model::new(ModelType::OpenAI, env::var("OPENAI_API_KEY").unwrap());
        Vectus {
            model,
            embeddings: Array2::zeros((0, 0)),
            storage_type,
            hnsw: HNSW::new(),
        }
    }

    pub fn add_documents(&mut self, docs: &Vec<Document>) {
        let mut embeddings: Vec<Vec<f64>> = Vec::new();

        for doc in docs {
            let embedding: Vec<f64> = match self.model.get_embedding(&doc.page_content) {
                Ok(embedding) => embedding,
                Err(e) => panic!("Error getting embedding: {}", e),
            };

            self.store_emb_db(Array1::from_vec(embedding.clone()));
            embeddings.push(embedding);
        }

        self.embeddings =
            Array2::from_shape_vec((docs.len(), embeddings[0].len()), embeddings.concat()).unwrap();
    }

    fn store_emb_db(&mut self, embeddings: Array1<f64>) {
        match self.storage_type {
            StorageType::InMemory => {}
            StorageType::Persistent => {}
        }
    }
}
