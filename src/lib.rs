#![allow(unused)]
use ndarray::Array2;
use std::env;

pub mod document;
use document::{DocBuilder, Document};

pub mod model;
use model::{Model, ModelType};

pub struct Vectus {
    pub model: Model,
    pub embeddings: Array2<f64>,
}

impl Vectus {
    pub fn new(model_name: ModelType) -> Self {
        let model = Model::new(ModelType::OpenAI, env::var("OPENAI_API_KEY").unwrap());
        Vectus {
            model,
            embeddings: Array2::zeros((0, 0)),
        }
    }

    pub fn add_documents(&mut self, docs: &Vec<Document>) {
        let mut embeddings: Vec<Vec<f64>> = Vec::new();

        for doc in docs {
            let embedding = match self.model.get_embedding(&doc.page_content) {
                Ok(embedding) => embedding,
                Err(e) => panic!("Error getting embedding: {}", e),
            };

            embeddings.push(embedding);
        }

        self.embeddings =
            Array2::from_shape_vec((docs.len(), embeddings[0].len()), embeddings.concat()).unwrap();
    }

    fn store_emb_db(&mut self, embeddings: Array2<f64>) {}
}
