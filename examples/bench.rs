//! Reproducible throughput benchmark for ostensible pure-Rust static scanning,
//! item selection, four-operator mutant generation, and optional end-to-end pytest runs.

use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use ostensible::mutations::generate_mutants;
use ostensible::pyscan::scan_source;
use ostensible::pyselect::selectable_test_items;
use ostensible::runner::pytest_importable;
use ostensible::{analyse_project_with_jobs, inspect_source_str};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let demo_dir = root.join("examples/demo_project");
    let test_calc =
        std::fs::read_to_string(demo_dir.join("test_calc.py")).expect("test_calc.py reads");
    let calc = std::fs::read_to_string(demo_dir.join("calc.py")).expect("calc.py reads");
    let test_greeter =
        std::fs::read_to_string(demo_dir.join("test_greeter.py")).expect("test_greeter.py reads");

    println!(
        "ostensible v{} benchmark (pure-Rust parser, scanner, selector, 4-op mutator)",
        env!("CARGO_PKG_VERSION")
    );

    // 1. Static tautology scan throughput across test_calc.py + test_greeter.py
    let scan_iters = 500usize;
    let start = Instant::now();
    for _ in 0..scan_iters {
        let f1 = scan_source(black_box(&test_calc), "test_calc.py", None, None).unwrap();
        let f2 = scan_source(black_box(&test_greeter), "test_greeter.py", None, None).unwrap();
        black_box((f1, f2));
    }
    let elapsed = start.elapsed().as_secs_f64();
    let files_per_sec = (scan_iters * 2) as f64 / elapsed;
    println!(
        "scan_source         files={:<6} ms/pair={:>7.3}  files/sec={:>8.0}",
        scan_iters * 2,
        (elapsed * 1_000.0) / scan_iters as f64,
        files_per_sec
    );

    // 2. Selectable item discovery throughput
    let select_iters = 500usize;
    let start = Instant::now();
    for _ in 0..select_iters {
        let items = selectable_test_items(black_box(&test_calc), None).unwrap();
        black_box(items);
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "selectable_items    iters={:<6} ms/run={:>7.3}   files/sec={:>8.0}",
        select_iters,
        (elapsed * 1_000.0) / select_iters as f64,
        select_iters as f64 / elapsed
    );

    // 3. Four-operator AST mutant generation
    let mut_iters = 500usize;
    let warm_muts = generate_mutants(&calc).unwrap();
    let start = Instant::now();
    for _ in 0..mut_iters {
        let mutants = generate_mutants(black_box(&calc)).unwrap();
        black_box(mutants);
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "generate_mutants    mutants={:<4} ms/run={:>7.3}   mutants/sec={:>8.0}",
        warm_muts.len(),
        (elapsed * 1_000.0) / mut_iters as f64,
        (mut_iters * warm_muts.len()) as f64 / elapsed
    );

    // 4. Combined pure-memory inspection (used by WASM playground)
    let insp_iters = 250usize;
    let start = Instant::now();
    for _ in 0..insp_iters {
        let out = inspect_source_str(
            black_box(&test_greeter),
            "test_greeter.py",
            black_box(&calc),
            &[],
            None,
        );
        black_box(out);
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "inspect_source_str  iters={:<6} ms/run={:>7.3}   inspections/sec={:>8.0}",
        insp_iters,
        (elapsed * 1_000.0) / insp_iters as f64,
        insp_iters as f64 / elapsed
    );

    // 5. Optional end-to-end batched pytest evaluation (1 vs 4 workers)
    let py = Path::new("python3");
    if pytest_importable(py) {
        for jobs in [1usize, 4usize] {
            let start = Instant::now();
            let analysis = analyse_project_with_jobs(&demo_dir, 30.0, py, jobs)
                .expect("demo_project analysis completes");
            let dt = start.elapsed().as_secs_f64();
            let total_mutants: usize = analysis.verdicts.iter().map(|v| v.outcomes.len()).sum();
            println!(
                "e2e_demo_project    jobs={:<2}      files={:<2}      mutants={:<3} secs={:.3}",
                jobs,
                analysis.verdicts.len(),
                total_mutants,
                dt
            );
        }
    } else {
        println!("e2e_demo_project    skipped (pytest not importable on python3)");
    }
}
