#[path = "bands/index.rs"]
mod bands;

fn main() {
    bands::runtime::run();
}
