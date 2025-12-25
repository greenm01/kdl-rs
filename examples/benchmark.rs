/// Performance benchmarks for kdl-rs parser
///
/// Run with: cargo run --release --example benchmark

use std::time::Instant;

struct BenchResult {
    name: String,
    total_time: f64,
    iterations: usize,
    avg_time: f64,
    ops_per_sec: f64,
    file_size: usize,
}

fn format_duration(seconds: f64) -> String {
    if seconds < 0.001 {
        format!("{:.1}μs", seconds * 1_000_000.0)
    } else if seconds < 1.0 {
        format!("{:.2}ms", seconds * 1000.0)
    } else {
        format!("{:.3}s", seconds)
    }
}

fn format_size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{}B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{}KB", bytes / 1024)
    } else {
        format!("{}MB", bytes / (1024 * 1024))
    }
}

fn format_rate(rate: f64) -> String {
    if rate < 1000.0 {
        format!("{:.1} ops/s", rate)
    } else if rate < 1_000_000.0 {
        format!("{:.1}K ops/s", rate / 1000.0)
    } else {
        format!("{:.2}M ops/s", rate / 1_000_000.0)
    }
}

fn benchmark(name: &str, content: &str, iterations: usize) -> BenchResult {
    let file_size = content.len();

    // Warmup
    for _ in 0..iterations.min(100) {
        let _ = content.parse::<kdl::KdlDocument>();
    }

    // Actual benchmark
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = content.parse::<kdl::KdlDocument>();
    }
    let elapsed = start.elapsed().as_secs_f64();

    let avg_time = elapsed / iterations as f64;
    let ops_per_sec = iterations as f64 / elapsed;

    BenchResult {
        name: name.to_string(),
        total_time: elapsed,
        iterations,
        avg_time,
        ops_per_sec,
        file_size,
    }
}

fn print_results(results: &[BenchResult]) {
    println!();
    println!("{}", "=".repeat(80));
    println!("  KDL Parser Benchmarks (Rust)");
    println!("{}", "=".repeat(80));
    println!();

    // Print header
    println!(
        "{:<30} {:<8} {:<12} {:<12} {:<15}",
        "Benchmark", "Size", "Iterations", "Avg Time", "Throughput"
    );
    println!("{}", "-".repeat(80));

    // Print each result
    for r in results {
        println!(
            "{:<30} {:<8} {:<12} {:<12} {:<15}",
            r.name,
            format_size(r.file_size),
            r.iterations,
            format_duration(r.avg_time),
            format_rate(r.ops_per_sec)
        );
    }

    println!();

    // Summary statistics
    let total_ops: usize = results.iter().map(|r| r.iterations).sum();
    let total_time: f64 = results.iter().map(|r| r.total_time).sum();
    let total_bytes: usize = results
        .iter()
        .map(|r| r.file_size * r.iterations)
        .sum();

    let avg_ops_per_sec = total_ops as f64 / total_time;
    let throughput_mbps = (total_bytes as f64 / total_time) / (1024.0 * 1024.0);

    println!("Summary:");
    println!("  Total operations: {}", total_ops);
    println!("  Total time: {}", format_duration(total_time));
    println!("  Average throughput: {}", format_rate(avg_ops_per_sec));
    println!("  Data processed: {}", format_size(total_bytes));
    println!("  MB/s: {:.2}", throughput_mbps);
    println!();
}

fn main() {
    let mut results = Vec::new();

    // Benchmark test files of varying sizes
    let benchmarks = [
        (
            "Cargo.kdl (small)",
            include_str!("Cargo.kdl"),
            10_000,
        ),
        (
            "ci.kdl (medium)",
            include_str!("ci.kdl"),
            5_000,
        ),
        (
            "website.kdl (medium)",
            include_str!("website.kdl"),
            5_000,
        ),
    ];

    for (name, content, iters) in benchmarks {
        println!("Running: {} ({} bytes, {} iterations)...", name, content.len(), iters);
        let result = benchmark(name, content, iters);
        results.push(result);
    }

    // Benchmark synthetic documents
    println!("Running: Synthetic (nodes)");
    let synthetic_nodes = r#"node1 "arg1" prop1="val1"
node2 123 prop2=456
node3 3.14 prop3="value"
"#.repeat(10);
    results.push(benchmark("Synthetic (30 nodes)", &synthetic_nodes, 10_000));

    println!("Running: Synthetic (deep nesting)");
    let mut deep_nest = String::new();
    for i in 1..=20 {
        deep_nest.push_str(&format!("level{} {{\n", i));
    }
    deep_nest.push_str("leaf \"value\"\n");
    for _ in 1..=20 {
        deep_nest.push_str("}\n");
    }
    results.push(benchmark("Synthetic (deep nesting)", &deep_nest, 10_000));

    println!("Running: Synthetic (wide)");
    let mut wide = String::new();
    for i in 1..=100 {
        wide.push_str(&format!("node{} \"arg\" key=\"val\"\n", i));
    }
    results.push(benchmark("Synthetic (100 nodes)", &wide, 5_000));

    print_results(&results);
}
