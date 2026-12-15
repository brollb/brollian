//! A pyo3 module entry point, likewise.
#[pymodule]
fn worker(m: &Bound<PyModule>) -> PyResult<()> {
    Ok(())
}

fn register() {}

fn convert() {}

fn build() {}

fn teardown() {}
