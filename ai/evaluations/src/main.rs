use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct EvaluationConfiguration {
    name: String,
    threshold: f64,
    metric: String,
}

#[derive(Debug, Deserialize)]
struct EvaluationCase {
    #[serde(rename = "input")]
    _input: String,
    #[serde(rename = "expected")]
    _expected: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let configuration_path = manifest_directory.join("evals.toml");
    let cases_path = manifest_directory
        .join("fixtures")
        .join("sample_cases.jsonl");

    let configuration_text = fs::read_to_string(configuration_path)?;
    let configuration: EvaluationConfiguration = toml::from_str(&configuration_text)?;

    let cases_text = fs::read_to_string(cases_path)?;
    let mut case_count = 0;
    for line in cases_text.lines().filter(|line| !line.trim().is_empty()) {
        serde_json::from_str::<EvaluationCase>(line)?;
        case_count += 1;
    }

    println!(
        "Loaded {} cases for {} (metric: {}, threshold: {})",
        case_count, configuration.name, configuration.metric, configuration.threshold
    );

    Ok(())
}
