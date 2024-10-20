use vectus::document::DocBuilder;
use vectus::{model::ModelType, StorageType, Vectus};

fn main() {
    let docs = vec![
        DocBuilder::new()
            .with_page_content("This is my journal, I'm Alice")
            .add_metadata("date", "2021-09-01")
            .add_metadata("author", "Alice")
            .add_metadata("title", "Journal")
            .build(),
        DocBuilder::new()
            .with_page_content("Bob's document")
            .add_metadata("date", "2021-09-01")
            .add_metadata("author", "Bob")
            .build(),
        DocBuilder::new()
            .with_page_content("Charlie's document")
            .add_metadata("date", "2021-09-01")
            .add_metadata("author", "Charlie")
            .build(),
    ];

    let mut vectus = Vectus::new(ModelType::OpenAI, StorageType::InMemory);
    vectus.add_documents(&docs);

    println!("{:?}", vectus.embeddings);
}
