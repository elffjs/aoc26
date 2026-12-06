use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("day1")?;
    let reader = BufReader::new(file);

    let mut id_counts: HashMap<_, usize> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line?.parse()?;

        *id_counts.entry(num).or_default() += 1;
    }

    let mut ids_by_count: Vec<_> = id_counts.keys().copied().collect();

    ids_by_count.sort_by_key(|id| id_counts[id]);

    let most_common_prod: i32 = ids_by_count.iter().rev().take(3).product();
    let least_common_prod: i32 = ids_by_count.iter().take(3).product();

    println!("Product of the three most common ids: {most_common_prod}");
    println!("Product of the three least common ids: {least_common_prod}");

    Ok(())
}
