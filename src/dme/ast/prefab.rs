use std::hash::{DefaultHasher, Hash, Hasher};

use pyo3::{
    Py, PyAny, PyResult, Python, pyclass, pymethods,
    types::{PyAnyMethods, PyDict, PyDictMethods},
};
use pyo3_stub_gen::derive::gen_stub_pyclass;

use crate::path::TypePath;

#[gen_stub_pyclass]
#[pyclass(module = "avulto.ast")]
pub struct Prefab {
    #[pyo3(get)]
    pub path: TypePath,
    #[pyo3(get)]
    pub vars: Py<PyAny>,
}

impl Prefab {
    pub fn vars_to_string(&self, py: Python<'_>) -> String {
        if let Ok(vardict) = self.vars.cast_bound::<PyDict>(py) {
            if vardict.is_empty() {
                return "".to_string();
            }
            let mut out = String::new();

            for (k, v) in vardict.iter() {
                out.push_str(&format!("{} = {}", k, v));
            }
            return out.to_string();
        }

        "".to_string()
    }
}

#[pymethods]
impl Prefab {
    fn __str__(&self) -> PyResult<String> {
        self.__repr__()
    }

    fn __repr__(&self) -> PyResult<String> {
        Ok(self.path.rel.to_string())
    }

    pub fn __eq__(&self, other: &Self, py: Python<'_>) -> PyResult<bool> {
        if !self.path.abs.eq(&other.path.abs) {
            return Ok(false);
        }

        if let Ok(vardict) = self.vars.cast_bound::<PyDict>(py) {
            if let Ok(othervardict) = other.vars.cast_bound::<PyDict>(py) {
                if !vardict.eq(othervardict)? {
                    return Ok(false);
                }
            }
        }

        Ok(true)
    }

    pub fn __hash__(&self, py: Python<'_>) -> PyResult<u64> {
        let mut s = DefaultHasher::new();
        self.path.hash(&mut s);
        if let Ok(vardict) = self.vars.cast_bound::<PyDict>(py) {
            vardict.hash()?.hash(&mut s);
        }

        Ok(s.finish())
    }
}
