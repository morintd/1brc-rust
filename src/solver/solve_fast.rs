use hashbrown::HashMap;
use memmap2::Mmap;
use std::collections::BTreeMap;
use std::fs::File;
use std::sync::{Arc, mpsc};
use std::{fmt, thread};

pub fn solve_fast(filename: String) -> Result<String, Box<dyn std::error::Error>> {
    let workers = thread::available_parallelism()?.get() as u64;

    let file = File::open(&filename)?;
    let file_size = file.metadata()?.len();
    let chunk_size = file_size / workers as u64;

    let mut station_map = BTreeMap::<Box<[u8]>, StationResult>::new();
    let (tx, rx) = mpsc::channel();

    let filename = Arc::new(filename);

    for i in 0..workers {
        let start = chunk_size * i;

        let end = if i == workers - 1 {
            file_size
        } else {
            chunk_size * (i + 1)
        };

        // For fun: not sure the performance overhead of Arc is worth the non-clone of a string.
        let filename = Arc::clone(&filename);
        let tx = tx.clone();

        thread::spawn(move || mmap_chunk_processor(filename, start, end, tx));
    }

    drop(tx);

    for chunk_stations in rx {
        for (station_name, chunk_station) in chunk_stations {
            station_map
                .entry(station_name)
                .and_modify(|station| {
                    station.total += chunk_station.total;
                    station.count += chunk_station.count;
                    station.minimum = station.minimum.min(chunk_station.minimum);
                    station.maximum = station.maximum.max(chunk_station.maximum);
                })
                .or_insert(chunk_station);
        }
    }

    let estimated_capacity = station_map.len() * 60;
    let mut result = String::with_capacity(estimated_capacity);

    station_map.into_iter().for_each(|(name, station)| {
        let name_str = std::str::from_utf8(&name).expect("Invalid UTF-8 in station name");
        result.push_str(&format!(
            "{}:{:.1}/{:.1}/{:.1};",
            name_str,
            station.minimum as f32 / 10.0,
            station.total as f32 / station.count as f32 / 10.0,
            station.maximum as f32 / 10.0
        ));
    });

    Ok(result)
}

fn parse_line(line: &[u8]) -> Option<(&[u8], &[u8])> {
    match line.iter().position(|&b| b == b';') {
        Some(pos) => Some((&line[..pos], &line[pos + 1..])),
        None => None,
    }
}

pub struct StationResult {
    pub total: i32,
    pub count: i32,
    pub minimum: i32,
    pub maximum: i32,
}

fn mmap_chunk_processor(
    filename: Arc<String>,
    start: u64,
    end: u64,
    tx: mpsc::Sender<HashMap<Box<[u8]>, StationResult>>,
) {
    let file = File::open(&*filename).unwrap();
    let mmap = unsafe { Mmap::map(&file).unwrap() };

    let chunk_stations = process_mmap_chunk(&mmap, start as usize, end as usize).unwrap();
    tx.send(chunk_stations).unwrap();
}

fn process_mmap_chunk(
    mmap: &Mmap,
    start: usize,
    end: usize,
) -> Result<HashMap<Box<[u8]>, StationResult>, Box<dyn std::error::Error>> {
    let mut station_map = HashMap::<Box<[u8]>, StationResult>::default();

    let mut pos = start;

    if start > 0 && mmap[start - 1] as char != '\n' {
        if let Some(newline_pos) = mmap[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|i| start + i)
        {
            pos = newline_pos + 1;
        } else {
            return Ok(station_map);
        }
    }

    while pos < end {
        let newline_pos = mmap[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|i| pos + i)
            .unwrap_or(end);

        let line = &mmap[pos..newline_pos];

        if line.is_empty() {
            pos = newline_pos + 1;
            continue;
        }

        if let Some((station_name, temp_str)) = parse_line(line) {
            let temperature = parse_temp(temp_str);

            station_map
                .entry_ref(station_name)
                .and_modify(|station| {
                    station.total += temperature;
                    station.count += 1;
                    station.minimum = station.minimum.min(temperature);
                    station.maximum = station.maximum.max(temperature);
                })
                .or_insert(StationResult {
                    total: temperature,
                    count: 1,
                    minimum: temperature,
                    maximum: temperature,
                });
        }

        pos = newline_pos + 1;
    }

    Ok(station_map)
}

fn parse_temp(temperature: &[u8]) -> i32 {
    let mut result = 0;
    let mut negative = false;

    for c in temperature {
        if *c == b'-' {
            negative = true;
            continue;
        }

        if *c == b'.' {
            continue;
        }

        result = result * 10 + (*c - b'0') as i32;
    }

    if negative { -result } else { result }
}

impl fmt::Display for StationResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{:.1}:{:.1}:{:.1};",
            self.total,
            self.minimum as f64 / 10.0,
            self.total as f64 / self.count as f64 / 10.0,
            self.maximum as f64 / 10.0
        )
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn should_return_expected() {
        let expected_file = "./assets/expected-medium.txt";
        let filename = "./assets/medium.txt";
        let result = solve_fast(filename.to_string()).unwrap();

        let expected = fs::read_to_string(expected_file).expect("Failed to read expected file");

        assert_eq!(result, expected, "Result doesn't match expected output");
    }
}
