mod models;
mod data;

fn main() {
    let t = data::load_products("./test.csv");
    match t {
        Ok(vec) => println!("values: {:?}", vec),
        Err(e) => println!("{e}")
    }
    println!("Hello, world!");
}
