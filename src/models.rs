#[derive(Debug)]
pub struct Product {
    pub name: String,
    pub price: f32,
    pub quantity: u32,
}

impl Product {
    pub fn new(name: String, price: f32, quantity: u32) -> Self {
        Product {
            name,
            price,
            quantity,
        }
    }
}
