use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input/day1")?;
    let reader = BufReader::new(file);

    // Have to annotate usize here because of the or_default later.
    let mut id_counts: HashMap<_, usize> = HashMap::new();

    for line in reader.lines() {
        let id: i32 = line?.parse()?;

        *id_counts.entry(id).or_default() += 1;
    }

    // We use copied because it's easier to work with i32, and it even takes
    // up less space than &i32.
    let mut ids_by_count: Vec<_> = id_counts.keys().copied().collect();

    // Count ties could produce ambiguity here, but from the problem statement
    // it seems clear that the data have been engineered to avoid this.
    ids_by_count.sort_unstable_by_key(|id| id_counts[id]);

    // We can call rev here because the Vec iterator is a DoubleEndedIterator,
    // and this operation is cheap.
    //
    // We need type annotations here because product can return anything
    // implementing Product<&i32>.
    let most_common_prod: i32 = ids_by_count.iter().rev().take(3).product();

    println!("Product of the three most common ids: {most_common_prod}");

    let least_common_prod: i32 = ids_by_count.iter().take(3).product();

    println!("Product of the three least common ids: {least_common_prod}");

    Ok(())
}
