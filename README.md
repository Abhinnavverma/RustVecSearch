# rustVecSearch

A lightweight, multi-threaded vector search engine implemented in Rust. `rustVecSearch` uses a split "Hot/Cold" index architecture to provide fast, concurrent vector insertions alongside efficient K-Means clustering for approximate nearest neighbor (ANN) search.

## Features

- **Hot/Cold Architecture**: Newly added vectors go into a lock-free "Hot Buffer" for immediate availability. Once a threshold is reached, vectors are flushed to the "Cold Index" in the background.
- **Background K-Means Clustering**: The cold storage uses K-Means clustering to partition the vector space, making searches over large datasets much faster.
- **Concurrency**: Built heavily with Rust's concurrency primitives (`Arc`, `RwLock`, `mpsc`). Ingestion and background clustering happen concurrently without freezing search queries.
- **Cosine Distance**: Simple and effective vector similarity calculations.

## Structure

- `src/model/index.rs` - Contains the core components: `SimpleIndex` (the main wrapper), `ColdIndex` (the clustered storage), and the background worker function.
- `src/internals/utils.rs` - Math and distance metrics (`calculate_distance`).
- `src/internals/constants.rs` - Configuration constants.

## Installation & Usage

1. Clone the repository and navigate into the folder:
   ```bash
   git clone <your-repo-url>
   cd rustVecSearch
   ```

2. Build the project:
   ```bash
   cargo build
   ```

3. Run the codebase:
   ```bash
   cargo run
   ```

### Example

```rust
use rustVecSearch::model::index::SimpleIndex;

fn main() {
    // Create an index for 128-dimensional vectors
    // Flush to the cold index every 1000 insertions
    let index = SimpleIndex::new(128, 1000);

    // Insert a vector
    index.add(1, vec![0.1; 128]);

    // Search for the closest vector
    let query = vec![0.1; 128];
    if let Some((id, distance)) = index.search(&query) {
        println!("Found vector {} at distance {}", id, distance);
    }
}
```

## License

MIT
