//! Performance regression check for CI.
//!
//! Runs a fixed set of microbenchmarks (rgx and PCRE2 on the seven
//! shared bench patterns from `rgx-bench::PATTERNS`), compares the
//! observed timings against a generated baseline, and exits with
//! code 1 if any **rgx-vs-PCRE2 ratio** has regressed by more than
//! the configured tolerance.
//!
//! Run the reference binary with `--update-baseline` to capture its
//! timings in `target/benchmark-regression/reference.toml`. Run the
//! candidate on the same machine and pass `--baseline` to both binaries
//! to use another path. The default path is relative to the repository root.
//!
//! Design choices:
//! - **Instant-based timing.** No criterion subprocess; the
//!   `--update-baseline` and `--check` paths share one timing loop
//!   so they're directly comparable.
//! - **Same-run reference.** Both binaries measure RGX and PCRE2
//!   under comparable hardware and runtime conditions so changes in
//!   the ratio can be assessed against the same control.
//! - **Tolerance is per-bench.** Some benches are noisier than
//!   others (especially `literal_simple` at ~16 ns where a single
//!   cache miss is a measurable %). The default tolerance is 20%;
//!   a stricter per-bench override could be added later if needed.
//!
//! Output format is a Markdown-friendly table so PR comments can
//! quote it directly.

use pcre2::bytes::Regex as PcreRegex;
use rgx_bench::{generate_test_data, PATTERNS};
use rgx_core::Regex;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

/// Number of timing samples per benchmark. Median across samples is
/// used to suppress outliers from GC / scheduler noise.
const SAMPLES: usize = 11;

/// Inner-loop iterations per sample. Sized so each sample takes
/// ~1-5 ms on modern hardware — long enough to amortize timer
/// resolution, short enough that the whole suite finishes in <30 s.
const ITERS_PER_SAMPLE: u64 = 10_000;

/// Default tolerance for rgx-vs-PCRE2 ratio regression. A 20% slack
/// allows for normal cross-run noise on shared CI runners while
/// catching the kind of regression that would have masked the 3.7×
/// `email_basic` gap before today's DFA `\b` work.
const DEFAULT_TOLERANCE_PCT: f64 = 20.0;
const DEFAULT_BASELINE_PATH: &str = "target/benchmark-regression/reference.toml";

#[derive(Clone, Debug)]
struct SampleResult {
    pattern: String,
    kind: BenchKind,
    rgx_ns: f64,
    pcre2_ns: f64,
}

impl SampleResult {
    fn ratio(&self) -> f64 {
        self.rgx_ns / self.pcre2_ns
    }
    fn key(&self) -> String {
        format!("{}/{}", self.kind.as_str(), self.pattern)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BenchKind {
    FindFirst,
    FindAll,
}

impl BenchKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::FindFirst => "find_first",
            Self::FindAll => "find_all",
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let update = args.iter().any(|a| a == "--update-baseline");
    let baseline_path: PathBuf = args
        .iter()
        .position(|a| a == "--baseline")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_BASELINE_PATH));
    let tolerance_pct: f64 = args
        .iter()
        .position(|a| a == "--tolerance-pct")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_TOLERANCE_PCT);

    let results = run_all_benches();

    if update {
        match write_baseline(&baseline_path, &results) {
            Ok(()) => {
                println!("baseline written to {}", baseline_path.display());
                println!();
                print_table(&results, None, tolerance_pct);
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("failed to write baseline: {e}");
                return ExitCode::from(2);
            }
        }
    }

    let baseline = match read_baseline(&baseline_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("failed to read baseline {}: {e}", baseline_path.display());
            eprintln!("(run the reference binary with --update-baseline to seed it)");
            return ExitCode::from(2);
        }
    };
    if let Err(message) = validate_baseline(&results, &baseline) {
        eprintln!("invalid baseline {}: {message}", baseline_path.display());
        return ExitCode::from(2);
    }
    let regressions = print_table(&results, Some(&baseline), tolerance_pct);
    if regressions > 0 {
        eprintln!();
        eprintln!(
            "❌ {regressions} bench{} regressed by >{tolerance_pct}% vs baseline",
            if regressions == 1 { "" } else { "es" }
        );
        ExitCode::from(1)
    } else {
        println!();
        println!("✅ all benches within {tolerance_pct}% of baseline");
        ExitCode::SUCCESS
    }
}

/// Run `find_first` on each shared pattern and time both rgx and
/// PCRE2 against representative input data. Returns the median time
/// per sample for both engines.
fn run_all_benches() -> Vec<SampleResult> {
    let mut out = Vec::new();
    for pattern in PATTERNS {
        // Use a 1 KB input — large enough that the per-call overhead
        // (compile lookup, dispatch chain) is amortized; small
        // enough that the suite finishes quickly.
        let input = generate_test_data(1_024, pattern.pattern);
        let rgx = Regex::compile(pattern.pattern).expect("rgx compile");
        let pcre2 = PcreRegex::new(pattern.pattern).expect("pcre2 compile");

        // find_first
        let rgx_ns = time_find_first_rgx(&rgx, &input);
        let pcre2_ns = time_find_first_pcre2(&pcre2, input.as_bytes());
        out.push(SampleResult {
            pattern: pattern.name.to_string(),
            kind: BenchKind::FindFirst,
            rgx_ns,
            pcre2_ns,
        });

        // find_all
        let rgx_ns = time_find_all_rgx(&rgx, &input);
        let pcre2_ns = time_find_all_pcre2(&pcre2, input.as_bytes());
        out.push(SampleResult {
            pattern: pattern.name.to_string(),
            kind: BenchKind::FindAll,
            rgx_ns,
            pcre2_ns,
        });
    }
    out
}

fn time_find_first_rgx(re: &Regex, input: &str) -> f64 {
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        for _ in 0..ITERS_PER_SAMPLE {
            black_box(re.find_first(black_box(input)));
        }
        samples.push(start.elapsed().as_nanos() as f64 / ITERS_PER_SAMPLE as f64);
    }
    median(&mut samples)
}

fn time_find_first_pcre2(re: &PcreRegex, input: &[u8]) -> f64 {
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        for _ in 0..ITERS_PER_SAMPLE {
            black_box(re.find(black_box(input)).ok().flatten());
        }
        samples.push(start.elapsed().as_nanos() as f64 / ITERS_PER_SAMPLE as f64);
    }
    median(&mut samples)
}

fn time_find_all_rgx(re: &Regex, input: &str) -> f64 {
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        for _ in 0..ITERS_PER_SAMPLE {
            black_box(re.find_all(black_box(input)));
        }
        samples.push(start.elapsed().as_nanos() as f64 / ITERS_PER_SAMPLE as f64);
    }
    median(&mut samples)
}

fn time_find_all_pcre2(re: &PcreRegex, input: &[u8]) -> f64 {
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        for _ in 0..ITERS_PER_SAMPLE {
            // Iterate find_iter to mirror rgx's find_all semantics:
            // non-overlapping matches, advance one byte past each
            // match.
            let mut count = 0usize;
            let mut pos = 0usize;
            while pos <= input.len() {
                match re.find_at(black_box(input), pos) {
                    Ok(Some(m)) => {
                        count += 1;
                        let next = if m.end() == m.start() {
                            m.start() + 1
                        } else {
                            m.end()
                        };
                        if next > input.len() {
                            break;
                        }
                        pos = next;
                    }
                    _ => break,
                }
            }
            black_box(count);
        }
        samples.push(start.elapsed().as_nanos() as f64 / ITERS_PER_SAMPLE as f64);
    }
    median(&mut samples)
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[values.len() / 2]
}

fn write_baseline(path: &PathBuf, results: &[SampleResult]) -> std::io::Result<()> {
    let mut out = String::new();
    out.push_str("# rgx-vs-PCRE2 benchmark baseline.\n");
    out.push_str("# Regenerate with: cargo run --release -p rgx-bench --bin regression_check -- --update-baseline\n");
    out.push_str("# Times are median ns/op across 11 samples × 10000 iterations.\n\n");
    for r in results {
        out.push_str(&format!(
            "[\"{}\"]\nrgx_ns = {}\npcre2_ns = {}\nratio = {}\n\n",
            r.key(),
            r.rgx_ns,
            r.pcre2_ns,
            r.ratio()
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, out)
}

fn read_baseline(path: &PathBuf) -> std::io::Result<BTreeMap<String, BaselineEntry>> {
    let raw = fs::read_to_string(path)?;
    let mut map = BTreeMap::new();
    let mut current_key: Option<String> = None;
    let mut current_entry = BaselineEntry::default();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            if let Some(k) = current_key.take() {
                map.insert(k, std::mem::take(&mut current_entry));
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("[\"").and_then(|s| s.strip_suffix("\"]")) {
            if let Some(k) = current_key.take() {
                map.insert(k, std::mem::take(&mut current_entry));
            }
            current_key = Some(rest.to_string());
        } else if let Some(rhs) = line.strip_prefix("rgx_ns = ") {
            current_entry.rgx_ns = rhs.parse().unwrap_or(0.0);
        } else if let Some(rhs) = line.strip_prefix("pcre2_ns = ") {
            current_entry.pcre2_ns = rhs.parse().unwrap_or(0.0);
        } else if let Some(rhs) = line.strip_prefix("ratio = ") {
            current_entry.ratio = rhs.parse().unwrap_or(0.0);
        }
    }
    if let Some(k) = current_key.take() {
        map.insert(k, current_entry);
    }
    Ok(map)
}

#[derive(Clone, Copy, Debug, Default)]
struct BaselineEntry {
    rgx_ns: f64,
    pcre2_ns: f64,
    ratio: f64,
}

fn validate_baseline(
    results: &[SampleResult],
    baseline: &BTreeMap<String, BaselineEntry>,
) -> Result<(), String> {
    for result in results {
        let key = result.key();
        let entry = baseline
            .get(&key)
            .ok_or_else(|| format!("missing measurement for {key}"))?;
        let timings = [entry.rgx_ns, entry.pcre2_ns, entry.ratio];
        if !timings
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0)
        {
            return Err(format!("expected positive, finite measurements for {key}"));
        }
    }
    Ok(())
}

/// Print a Markdown table summarising results and (when a baseline
/// is provided) flagging regressions. Returns the number of
/// regressions detected.
fn print_table(
    results: &[SampleResult],
    baseline: Option<&BTreeMap<String, BaselineEntry>>,
    tolerance_pct: f64,
) -> usize {
    if baseline.is_some() {
        println!("| bench | rgx (ns) | pcre2 (ns) | ratio | baseline ratio | Δ% | status |");
        println!("|---|---:|---:|---:|---:|---:|---|");
    } else {
        println!("| bench | rgx (ns) | pcre2 (ns) | ratio |");
        println!("|---|---:|---:|---:|");
    }
    let mut regressions = 0;
    for r in results {
        let cur_ratio = r.ratio();
        match baseline {
            Some(b) => {
                let base_ratio = b[&r.key()].ratio;
                // Worse means higher ratio (rgx slower vs PCRE2).
                let delta_pct = (cur_ratio - base_ratio) / base_ratio * 100.0;
                let status = if delta_pct > tolerance_pct {
                    regressions += 1;
                    "❌ regressed"
                } else if delta_pct < -tolerance_pct {
                    "🚀 improved"
                } else {
                    "✅ stable"
                };
                println!(
                    "| {} | {:.0} | {:.0} | {:.2} | {:.2} | {:+.1}% | {} |",
                    r.key(),
                    r.rgx_ns,
                    r.pcre2_ns,
                    cur_ratio,
                    base_ratio,
                    delta_pct,
                    status
                );
            }
            None => {
                println!(
                    "| {} | {:.0} | {:.0} | {:.2} |",
                    r.key(),
                    r.rgx_ns,
                    r.pcre2_ns,
                    cur_ratio
                );
            }
        }
    }
    regressions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_requires_valid_measurements_for_every_case() {
        let result = SampleResult {
            pattern: "literal_simple".into(),
            kind: BenchKind::FindFirst,
            rgx_ns: 10.0,
            pcre2_ns: 20.0,
        };
        let key = result.key();
        let results = [result];
        let mut baseline = BTreeMap::new();
        assert!(validate_baseline(&results, &baseline).is_err());

        let valid = BaselineEntry {
            rgx_ns: 10.0,
            pcre2_ns: 20.0,
            ratio: 0.5,
        };
        for invalid_ratio in [0.0, f64::NAN, f64::INFINITY] {
            baseline.insert(
                key.clone(),
                BaselineEntry {
                    ratio: invalid_ratio,
                    ..valid
                },
            );
            assert!(validate_baseline(&results, &baseline).is_err());
        }

        baseline.insert(key, valid);
        assert!(validate_baseline(&results, &baseline).is_ok());
    }
}
