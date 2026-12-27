use std::fs;
use std::io;
use std::collections::HashMap;

fn convert_file_to_strings() -> Result<Vec<String>, io::Error> {
    let content = fs::read_to_string("data.txt")?;

    let strings = content
        .trim()
        .split(',')
        .map(|s| s.to_string())
        .collect();

    Ok(strings)
}

fn hash_algo(string: &str) -> i32 {
    let mut current_val = 0;

    for byte in string.bytes() {
        current_val += byte as i32;
        current_val *= 17;
        current_val %= 256;
    }

    current_val
}

fn sum_1() -> Result<i32, io::Error> {
    let strings = convert_file_to_strings()?;

    let sum = strings
        .iter()
        .map(|string| hash_algo(string))
        .sum();

    Ok(sum)
}

struct Data {
    value: String,
    index: usize,
}

fn get_strings_mapped(strings: Vec<String>) -> HashMap<i32, HashMap<String, Data>> {
    let mut strings_map: HashMap<i32, HashMap<String, Data>> = HashMap::new();

    for string in strings.iter() {
        if let Some((key, value)) = string.split_once('=') {
            let hash = hash_algo(key);

            let entries = strings_map.entry(hash).or_insert_with(HashMap::new);

            if let Some(entry) = entries.get_mut(key) {
                entry.value = value.to_string();
            } else {
                let index = entries.len() + 1;

                entries.insert(
                    key.to_string(),
                    Data {
                        value: value.to_string(),
                        index,
                    },
                );
            }
        } else {
            let key = &string[..string.len() - 1];
            let hash = hash_algo(key);

            if let Some(entries) = strings_map.get_mut(&hash) {
                if let Some(removed) = entries.remove(key) {
                    for entry in entries.values_mut() {
                        if entry.index > removed.index {
                            entry.index -= 1;
                        }
                    }
                }
            }
        }
    }

    strings_map
}

fn calc_sum(strings_map: HashMap<i32, HashMap<String, Data>>) -> i32 {
    let mut total = 0;

    for (hash, string_to_data) in strings_map.iter() {
        for data in string_to_data.values() {
            let value = data.value.parse::<i32>().unwrap_or(0);

            total += (hash + 1) * data.index as i32 * value;
        }
    }

    total
}

fn sum_2() -> Result<i32, io::Error> {
    let strings = convert_file_to_strings()?;
    let mapped_data = get_strings_mapped(strings);
    let sum = calc_sum(mapped_data);

    Ok(sum)
}

fn main() {
    match sum_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match sum_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}