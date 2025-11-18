mod models;
mod data;

fn main() {
    let t = data::Products::from_file("./test.csv");

    println!("Count: {}", t.count());
    println!("Most expensive: {:?}", t.get_most_expensive());
    println!("Low quantity: {:?}", t.get_low_quantities(120));
    println!("Hello, world!");
}
