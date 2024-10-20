#![allow(unused)]
use ndarray::{Array1, Array2};
use std::env;

pub mod document;
pub(crate) mod hnsw;
pub mod model;

use document::{DocBuilder, Document};
use hnsw::{HNSWInitializer, HNSWNode, HNSW};
use model::{Model, ModelType};

#[derive(Debug)]
pub enum StorageType {
    InMemory,
    Persistent,
}

pub struct Vectus {
    pub model: Model,
    pub embeddings: Array2<f64>,
    pub documents: Vec<Document>,
    storage_type: StorageType,
    hnsw: HNSW,
}

impl Vectus {
    pub fn new(model_name: ModelType, storage_type: StorageType) -> Vectus {
        let model = Model::new(
            ModelType::OpenAI,
            env::var("OPENAI_API_KEY").expect("API key not found!"),
        );

        let initializer = HNSWInitializer {
            max_level: 12,
            ef_construction: 400,
            m: 32,
            m_max: 64,
            norm: 0.8,
            entry: None,
        };

        Vectus {
            model,
            embeddings: Array2::zeros((0, 0)),
            documents: Vec::new(),
            storage_type,
            hnsw: HNSW::new(initializer),
        }
    }

    pub fn add_documents(&mut self, docs: &Vec<Document>) -> Result<(), String> {
        let mut embeddings: Vec<Vec<f64>> = Vec::new();

        if docs.len() == 0 {
            return Err("No documents to add!".to_string());
        }

        for doc in docs {
            let embedding: Vec<f64> = match self.model.get_embedding(&doc.page_content) {
                Ok(embedding) => embedding,
                Err(e) => panic!("Error getting embedding: {}", e),
            };

            self.store_emb_db(Array1::from_vec(embedding.clone()));
            embeddings.push(embedding);
            self.documents.push(doc.clone());
        }

        self.embeddings =
            Array2::from_shape_vec((docs.len(), embeddings[0].len()), embeddings.concat()).unwrap();

        Ok(())
    }

    fn store_emb_db(&mut self, embedding: Array1<f64>) {
        match self.storage_type {
            StorageType::InMemory => {
                let level = self.hnsw.random_level();
                let mut node = HNSWNode::new(embedding.clone(), self.hnsw.len(), level);
                self.hnsw.insert(node);
            }
            StorageType::Persistent => {
                panic!("{:?} Not implemented yet!", self.storage_type);
            }
        }
    }
}
