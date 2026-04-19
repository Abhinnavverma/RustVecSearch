pub mod internals;
pub mod model;

use crate::model::index::SimpleIndex;

fn main() {
    let my_index = SimpleIndex::new(128, 1000);
    println!("Created an Index with dimension : {:#?}", my_index);
}
