use std::{collections::HashMap, error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let program = read_to_string("input/day2")?.trim().to_string();

    let pattern = "roygbv";
    let pattern_len = pattern.len();

    let mut color_positions = HashMap::new();

    for (i, c) in pattern.chars().into_iter().enumerate() {
        color_positions.insert(c, i);
    }

    let mut pos = 0;

    for c in program.chars() {
        let cur_offset = pos % pattern_len;
        let next_offset = color_positions.get(&c).unwrap();

        if *next_offset > cur_offset {
            pos += *next_offset - cur_offset;
        } else {
            pos += *next_offset + (pattern_len - cur_offset);
        }
    }

    println!("Distance travelled: {pos}");

    Ok(())
}
