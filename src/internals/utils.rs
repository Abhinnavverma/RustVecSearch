pub fn calculate_distance(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "Vectors must be of equal length");
    let mut dot_product: f32 = 0.0;
    let mut magnitude_a: f32 = 0.0;
    let mut magnitude_b: f32 = 0.0;
    for i in 0..a.len() {
        dot_product += a[i] * b[i];
        magnitude_a += a[i] * a[i];
        magnitude_b += b[i] * b[i];
    }
    magnitude_a = magnitude_a.sqrt();
    magnitude_b = magnitude_b.sqrt();

    (1.0 - (dot_product / (magnitude_a * magnitude_b)))
}
