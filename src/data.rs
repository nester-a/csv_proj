use crate::models::Product;
use csv::Error;

pub fn load_products(file_path: &str) -> Result<Vec<Product>, Error> {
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
