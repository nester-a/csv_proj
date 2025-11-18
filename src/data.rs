use crate::models::Product;
use csv::Error;

pub struct Products {
    items: Vec<Product>,
}

impl Products {
    pub fn from_file(file_path: &str) -> Self {
        let vec = match load_products(file_path) {
            Ok(res) => res,
            Err(_) => Vec::new(),
        };
        Products { items: vec }
    }

    pub fn count(&self) -> u32 {
        self.items.len() as u32
    }

    pub fn get_most_expensive(&self) -> Option<&Product> {
        if self.items.is_empty() {
            return None;
        }

        let mut most_expensive = self.items.first().unwrap();

        for prd in &self.items[1..] {
            if prd.price > most_expensive.price {
                most_expensive = prd;
            }
        }

        Some(most_expensive)
    }

    pub fn get_low_quantities(&self, target_quantity: u32) -> Option<Vec<&Product>> {
        if self.items.is_empty() {
            return None;
        }

        let mut vec: Vec<&Product> = Vec::new();

        for prd in &self.items {
            if prd.quantity <= target_quantity {
                vec.push(prd);
            }
        }

        if vec.is_empty() {
            return None;
        }
        else {
            Some(vec)
        }
    }
}

fn load_products(file_path: &str) -> Result<Vec<Product>, Error> {
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b',')
        .from_path(file_path)?;

    let mut result: Vec<Product> = Vec::new();

    for row in rdr.records() {
        let record = row?;

        let values: Vec<&str> = record.iter().collect();

        let prd = Product::new(
            String::from(values[0]),
            values[1].parse().unwrap(),
            values[2].parse().unwrap(),
        );
        result.push(prd);
    }

    Ok(result)
}
