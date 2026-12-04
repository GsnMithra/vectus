<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/hero-dark.svg">
  <img alt="Vectus: a vector database written from scratch in Rust." src=".github/readme/hero-light.svg">
</picture>

**Vectus** (alpha) is a high-performance, graph-based vector database built from scratch in Rust. It provides efficient similarity search capabilities for large-scale vector data, making it ideal for applications like recommendation systems, image retrieval, natural language processing, and more.

Vectus uses a custom implementation of the **Hierarchical Navigable Small World (HNSW)** algorithm, allowing for scalable and fast nearest neighbor search across high-dimensional spaces. It includes advanced indexing techniques, such as graph-based structures and key-value store functionalities, all built with Rust for optimal performance.

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/pipeline-dark.svg">
  <img alt="How documents and queries flow through Vectus: split, embed, insert into the HNSW graph; query, embed, search, top k." src=".github/readme/pipeline-light.svg">
</picture>

1. **Split:** `recursive_character_text_split` cuts long text into chunks of up to 1,000 characters (overlap optional) and wraps each one in a `Document` with metadata.
2. **Embed:** `add_documents` joins each document's content and metadata into one string and embeds it with OpenAI `text-embedding-3-large`.
3. **Index:** each embedding is inserted into the in-memory HNSW graph.
4. **Search:** `get_k_relevant_documents` embeds the query the same way, walks the graph, and returns the top `k` documents.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/hnsw-search-dark.svg">
  <img alt="How a search moves through the HNSW graph: from the entry point on the top level, greedy steps toward the query, dropping a level each time, ending at level 0." src=".github/readme/hnsw-search-light.svg">
</picture>

The graph has levels. Higher levels hold fewer vectors joined by long links, so a search covers ground quickly up there. Level 0 holds every vector with short local links. A search starts at the entry point on the top level, keeps stepping to whichever neighbour is closer to the query, drops a level when no neighbour is closer, and finishes at level 0.

## Features

-   **Graph-based Indexing**: Efficient similarity search using the HNSW algorithm.
-   **Customizable Storage**: Store vector embeddings and metadata in a compact, efficient format.
-   **High-speed Queries**: Designed for real-time applications with prioritized speed over memory usage.
-   **Scalable Insertion**: Supports insertion of millions of vectors with logarithmic scaling on search times.
-   **Key-Value Store Integration**: Similar to **sled**, with custom support for vector embeddings.
-   **Normalization and Custom Metric Support**: Allows for flexible distance measures (e.g., cosine similarity).

## Key Components

### HNSW (Hierarchical Navigable Small World)

Vectus employs the HNSW algorithm for fast and scalable nearest-neighbor searches in high-dimensional vector spaces. The implementation prioritizes speed, with graph-based indexing for efficient search operations.

### Vector Storage

Vectors are stored efficiently and can be written to disk in an organized, retrievable manner. This supports both in-memory and persistent storage solutions, making Vectus adaptable for various use cases.

### Customizable Distance Metrics

Vectus provides flexibility in defining custom distance metrics or normalization factors, allowing users to optimize search results based on specific needs.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
