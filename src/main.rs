use std::{collections::HashMap, fs::File, io::{self, BufRead, BufReader}};

fn main() -> io::Result<()> {
    let file = File::open("day1")?;
    let reader = BufReader::new(file);

    let mut id_counts = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: i32 = line.parse().unwrap();

        if let Some(old_count) = id_counts.get(&num) {
            id_counts.insert(num, old_count+1);
        } else {
            id_counts.insert(num, 1);
        }
    }

    let mut id_counts_ranked = Vec::new();

    for (num, count) in &id_counts {
        id_counts_ranked.push((count, num));
    }

    id_counts_ranked.sort();

    let unique_id_ct = id_counts.len();

    let mut most_common_prod = 1;

    for i in unique_id_ct-3..unique_id_ct {
        most_common_prod *= id_counts_ranked[i].1;
    }

    let mut least_common_prod = 1;

    for i in 0..3 {
        least_common_prod *= id_counts_ranked[i].1;
    }

    println!("{:?}", most_common_prod);
    println!("{:?}", least_common_prod);

    Ok(())
}
