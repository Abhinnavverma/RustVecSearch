use crate::internals::constants::K_MEANS_CLUSTER_NUMBERS;
use crate::internals::utils::calculate_distance;
use std::collections::HashMap;
use std::sync::{Arc, RwLock, mpsc};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct VectorEntry {
    pub id: usize,
    pub data: Vec<f32>,
}

#[derive(Debug, Clone)]
pub struct ColdIndex {
    pub centroids: Vec<Vec<f32>>,
    pub clusters: HashMap<usize, Vec<VectorEntry>>,
}

impl ColdIndex {
    pub fn new() -> Self {
        Self {
            centroids: Vec::new(),
            clusters: HashMap::new(),
        }
    }
    fn find_closest_centroid_id(&self, query: &[f32]) -> usize {
        let mut min_distance = f32::INFINITY;
        let mut closest_id = 0;

        for (id, centroid_coords) in self.centroids.iter().enumerate() {
            let dist = calculate_distance(query, centroid_coords);
            if dist < min_distance {
                min_distance = dist;
                closest_id = id;
            }
        }
        closest_id
    }

    pub fn append_batch(&mut self, data_to_cluster: Vec<VectorEntry>) {
        for entry in data_to_cluster {
            let centroid_id = self.find_closest_centroid_id(&entry.data);

            self.clusters.entry(centroid_id).or_default().push(entry);
        }
    }

    pub fn search(&self, query: &[f32]) -> Option<(usize, f32)> {
        if self.centroids.is_empty() {
            return None;
        }
        let best_centroid_id = self.find_closest_centroid_id(query);

        let cluster = self.clusters.get(&best_centroid_id)?;

        if cluster.is_empty() {
            return None;
        }

        let mut min_distance = f32::INFINITY;
        let mut best_vector_id = cluster[0].id;

        for entry in cluster {
            let dist = calculate_distance(query, &entry.data);

            if dist < min_distance {
                min_distance = dist;
                best_vector_id = entry.id;
            }
        }

        Some((best_vector_id, min_distance))
    }
}

#[derive(Debug, Clone)]
pub struct SimpleIndex {
    dimension: usize,
    threshold: usize,

    hot_buffer: Arc<RwLock<Vec<VectorEntry>>>,

    index: Arc<RwLock<ColdIndex>>,
    tx: mpsc::Sender<()>,
}

impl SimpleIndex {
    pub fn new(dimension: usize, threshold: usize) -> Self {
        let hot_buffer = Arc::new(RwLock::new(Vec::new()));
        let index = Arc::new(RwLock::new(ColdIndex::new()));
        let (tx, rx) = mpsc::channel();

        let worker_hot = Arc::clone(&hot_buffer);
        let worker_index = Arc::clone(&index);

        start_background_worker(worker_hot, worker_index, rx, threshold);

        Self {
            dimension,
            threshold,
            hot_buffer,
            index,
            tx,
        }
    }
    fn search_hot(&self, query: &[f32]) -> Option<(usize, f32)> {
        let hot_guard = self.hot_buffer.read().unwrap();

        let mut min_distance = f32::INFINITY;
        let mut best_id = None;

        for entry in hot_guard.iter() {
            let dist = calculate_distance(query, &entry.data);
            if dist < min_distance {
                min_distance = dist;
                best_id = Some(entry.id);
            }
        }

        best_id.map(|id| (id, min_distance))
    }

    pub fn add(&self, id: usize, data: Vec<f32>) {
        assert_eq!(
            self.dimension,
            data.len(),
            "Dimension of vector should be equal to"
        );
        let new_entry = VectorEntry { id, data };
        let mut buffer_guard = self.hot_buffer.write().unwrap();
        buffer_guard.push(new_entry);
        if buffer_guard.len() >= self.threshold {
            let _ = self.tx.send(());
        }
    }

    pub fn search(&self, query: &[f32]) -> Option<(usize, f32)> {
        let hot_best = self.search_hot(query);

        let cold_best = self.index.read().unwrap().search(query);

        match (hot_best, cold_best) {
            (Some((hot_id, hot_dist)), Some((cold_id, cold_dist))) => {
                if hot_dist < cold_dist {
                    Some((hot_id, hot_dist))
                } else {
                    Some((cold_id, cold_dist))
                }
            }
            (Some(hot_result), None) => Some(hot_result),

            (None, Some(cold_result)) => Some(cold_result),

            (None, None) => None,
        }
    }
}

fn start_background_worker(
    hot_buffer: Arc<RwLock<Vec<VectorEntry>>>,
    index: Arc<RwLock<ColdIndex>>,
    rx: mpsc::Receiver<()>,
    threshold: usize,
) {
    thread::spawn(move || {
        loop {
            if rx.recv().is_err() {
                println!("Database shutting down, stopping background worker.");
                break;
            }
            let data_to_cluster = {
                let mut guard = hot_buffer.write().unwrap();
                std::mem::take(&mut *guard)
            };

            if !data_to_cluster.is_empty() {
                let mut index_guard = index.write().unwrap();
                if index_guard.centroids.is_empty() {
                    println!("Training initial index with {} vectors...", data_to_cluster.len());
                    *index_guard = run_k_means(data_to_cluster, K_MEANS_CLUSTER_NUMBERS);
                } else {
                    index_guard.append_batch(data_to_cluster);
                }
            }
        }
    });
}

pub fn run_k_means(data: Vec<VectorEntry>, k: usize) -> ColdIndex {
    let mut index = ColdIndex::new();

    if data.is_empty() || k == 0 {
        return index;
    }

    let dimensions = data[0].data.len();

    let actual_k = std::cmp::min(k, data.len());

    for i in 0..actual_k {
        index.centroids.push(data[i].data.clone());
    }

    let iterations = 10;

    for _epoch in 0..iterations {
        index.clusters.clear();

        index.append_batch(data.clone());

        for (centroid_id, cluster_vectors) in index.clusters.iter() {
            if cluster_vectors.is_empty() {
                continue;
            }

            let mut new_centroid = vec![0.0; dimensions];

            for entry in cluster_vectors {
                for i in 0..dimensions {
                    new_centroid[i] += entry.data[i];
                }
            }

            let count = cluster_vectors.len() as f32;
            for i in 0..dimensions {
                new_centroid[i] /= count;
            }

            index.centroids[*centroid_id] = new_centroid;
        }
    }

    index
}
