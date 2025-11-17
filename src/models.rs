#[derive(Debug)]
pub struct Product {
    name: String,
    price: f32,
    quantity: i32,
}

impl Product {
    pub fn new(name: String, price: f32, quantity: i32) -> Self {
        Product {
            name,
            price,
            quantity,
        }
    }
}
