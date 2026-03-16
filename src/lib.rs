use pyo3::prelude::*;
use std::collections::HashMap;

/// Parse a very simple WDL string
#[pyfunction]
fn parse_wdl(content: &str) -> PyResult<HashMap<String, Vec<String>>> {
    let mut tasks = Vec::new();
    let mut workflows = Vec::new();

    for line in content.lines() {
        let line = line.trim();

        if line.starts_with("task ") {
            if let Some(name) = line.split_whitespace().nth(1) {
                tasks.push(name.to_string());
            }
        }

        if line.starts_with("workflow ") {
            if let Some(name) = line.split_whitespace().nth(1) {
                workflows.push(name.to_string());
            }
        }
    }

    let mut result = HashMap::new();
    result.insert("tasks".to_string(), tasks);
    result.insert("workflows".to_string(), workflows);

    Ok(result)
}

/// Python module
#[pymodule]
fn rust_py_wdl(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_wdl, m)?)?;
    Ok(())
}