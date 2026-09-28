use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

mod filter;
mod parser;
mod tokenizer;
mod vocab;

use filter::filter_ticket_indices;
use parser::{parse_dsl as rs_parse_dsl, DSLCommand as InternalDSLCommand};

fn json_value_to_py<'py>(py: Python<'py>, val: &serde_json::Value) -> PyResult<PyObject> {
    match val {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(b.into_py(py)),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_py(py))
            } else if let Some(f) = n.as_f64() {
                Ok(f.into_py(py))
            } else {
                Ok(n.to_string().into_py(py))
            }
        }
        serde_json::Value::String(s) => Ok(s.into_py(py)),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty_bound(py);
            for item in arr {
                list.append(json_value_to_py(py, item)?)?;
            }
            Ok(list.into_py(py))
        }
        serde_json::Value::Object(map) => {
            let dict = PyDict::new_bound(py);
            for (k, v) in map {
                dict.set_item(k, json_value_to_py(py, v)?)?;
            }
            Ok(dict.into_py(py))
        }
    }
}

#[pyclass(name = "DSLCommand")]
#[derive(Clone)]
pub struct PyDSLCommand {
    #[pyo3(get, set)]
    pub verb: String,
    #[pyo3(get, set)]
    pub object_type: Option<String>,
    #[pyo3(get, set)]
    pub target: Option<String>,
    #[pyo3(get, set)]
    pub raw: String,
    pub(crate) internal: InternalDSLCommand,
}

#[pymethods]
impl PyDSLCommand {
    #[getter]
    pub fn is_valid(&self) -> bool {
        self.internal.is_valid()
    }

    #[getter]
    pub fn params<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new_bound(py);
        for (k, v) in &self.internal.params {
            dict.set_item(k, json_value_to_py(py, v)?)?;
        }
        Ok(dict)
    }

    pub fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new_bound(py);
        dict.set_item("verb", &self.verb)?;
        dict.set_item("object_type", &self.object_type)?;
        dict.set_item("target", &self.target)?;
        dict.set_item("params", self.params(py)?)?;
        Ok(dict)
    }

    fn __repr__(&self) -> String {
        format!(
            "DSLCommand(verb='{}', object_type={:?}, target={:?})",
            self.verb, self.object_type, self.target
        )
    }
}

#[pyfunction]
fn parse_dsl(text: &str) -> PyDSLCommand {
    let cmd = rs_parse_dsl(text);
    PyDSLCommand {
        verb: cmd.verb.clone(),
        object_type: cmd.object_type.clone(),
        target: cmd.target.clone(),
        raw: cmd.raw.clone(),
        internal: cmd,
    }
}

#[pyfunction]
fn evaluate_filter<'py>(
    tickets: &Bound<'py, PyList>,
    criteria: &Bound<'py, PyDict>,
) -> PyResult<Vec<usize>> {
    filter_ticket_indices(tickets, criteria)
}

#[pymodule]
fn planfile_dsl_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_dsl, m)?)?;
    m.add_function(wrap_pyfunction!(evaluate_filter, m)?)?;
    m.add_class::<PyDSLCommand>()?;
    Ok(())
}
