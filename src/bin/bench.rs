use std::time::Instant;
use std::hint::black_box;
use increasing_array::{greedy_with_copy, greedy_tracking};
use std::fs;

fn main() {
    let test_dir = "tests/inout";
    let mut test_cases = Vec::new();

    if let Ok(entries) = fs::read_dir(test_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("in") {
                let output_file = path.with_extension("out");
                if output_file.exists() {
                    test_cases.push(path);
                }
            }
        }
    }

    if test_cases.is_empty() {
        println!("No test cases found. Run `cargo build` first.");
        return;
    }

    test_cases.sort_by_key(|p| {
        p.file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<u32>()
            .unwrap_or(0)
    });

    println!("{:>10} | {:>15} | {:>15} | {:>15}",
             "n", "Copy (ms)", "Tracking (ms)", "Diff (ms)");
    println!("{:-<10}-+-{:-<15}-+-{:-<15}-+-{:-<15}", "", "", "", "");

    for input_file in &test_cases {
        let content = fs::read_to_string(input_file).unwrap();
        let mut lines = content.lines();
        let _n: usize = lines.next().unwrap().trim().parse().unwrap_or(0);

        let arr: Vec<i64> = lines
            .next()
            .unwrap_or("")
            .split_whitespace()
            .map(|x| x.parse().unwrap_or(0))
            .collect();

        if arr.is_empty() {
            continue;
        }

        // Copy version
        let start = Instant::now();
        let _ = black_box(greedy_with_copy(&arr));
        let dur_copy = start.elapsed();

        // Tracking version
        let start = Instant::now();
        let _ = black_box(greedy_tracking(&arr));
        let dur_track = start.elapsed();

        let copy_ms = dur_copy.as_secs_f64() * 1000.0;
        let track_ms = dur_track.as_secs_f64() * 1000.0;
        let diff_ms = copy_ms - track_ms;

        println!(
            "{:>10} | {:>15.2} | {:>15.2} | {:>15.2}",
            arr.len(), copy_ms, track_ms, diff_ms
        );
    }
}