use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

// Please don't read this code, I wrote it as a counter-example like I had to sabotage myself
pub fn solve_slow(filename: String) -> Result<String, Box<dyn std::error::Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut station_map = HashMap::<String, StationResult>::default();
    let mut i = 0;

    for line in reader.lines() {
        let line = line?;

        if let Some((station_name, temp_str)) = parse_line(&line) {
            if let Ok(temperature_float) = temp_str.parse::<f32>() {
                let temperature = (temperature_float * 10.0) as i32;

                station_map
                    .entry(station_name.to_string())
                    .and_modify(|station| {
                        station.total += temperature;
                        station.count += 1;
                        station.minimum = station.minimum.min(temperature);
                        station.maximum = station.maximum.max(temperature);
                    })
                    .or_insert(StationResult {
                        name: station_name.to_string(),
                        total: temperature,
                        count: 1,
                        minimum: temperature,
                        maximum: temperature,
                    });

                i += 1;

                if i % 10000000 == 0 {
                    println!("{} percent", i / 10000000);
                }
            } else {
                continue;
            }
        }
    }

    let mut results = Vec::new();

    for (_, station) in station_map {
        results.push(station);
    }

    results.sort_by_key(|station| station.name.clone());
    let mut result_string = String::new();
    for station in results {
        result_string.push_str(&station.name);
        result_string.push_str(":");
        result_string.push_str(&format!("{:.1}", station.minimum as f32 / 10.0));
        result_string.push_str("/");
        result_string.push_str(&format!(
            "{:.1}",
            station.total as f32 / station.count as f32 / 10.0
        ));
        result_string.push_str("/");
        result_string.push_str(&format!("{:.1}", station.maximum as f32 / 10.0));
        result_string.push_str(";");
    }

    Ok(result_string)
}

fn parse_line(line: &String) -> Option<(&str, &str)> {
    if let Some(pos) = line.find(';') {
        Some((&line[..pos], &line[pos + 1..]))
    } else {
        None
    }
}

pub struct StationResult {
    pub name: String,
    pub total: i32,
    pub count: i32,
    pub minimum: i32,
    pub maximum: i32,
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn should_return_expected() {
        let expected_file = "./assets/expected-medium.txt";
        let filename = "./assets/medium.txt";
        let result = solve_slow(filename.to_string()).unwrap();

        let expected = fs::read_to_string(expected_file).expect("Failed to read expected file");

        assert_eq!(result, expected, "Result doesn't match expected output");
    }
}
