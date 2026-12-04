use pyo3::{
    Bound, Py, PyAny, PyResult, Python,
    exceptions::PyTypeError,
    types::{PyAnyMethods, PyTuple, PyTupleMethods, PyType, PyTypeMethods},
};

use super::Node;
use crate::dme::type_def::PythonIter;

pub(crate) fn extract_node_types<'py>(
    node_types: &Bound<'py, PyTuple>,
    py: Python<'py>,
) -> PyResult<Vec<Bound<'py, PyType>>> {
    let node_base = py.get_type::<Node>();
    let mut types = Vec::with_capacity(node_types.len());
    for item in node_types.iter() {
        let ty = item
            .cast_into::<PyType>()
            .map_err(|_| PyTypeError::new_err("find() arguments must be Node types"))?;
        if !ty.is_subclass(&node_base)? {
            return Err(PyTypeError::new_err(format!(
                "expected a Node subclass, got {}",
                ty.name()?
            )));
        }
        types.push(ty);
    }
    Ok(types)
}

fn matches_types(obj: &Bound<'_, PyAny>, types: &[Bound<'_, PyType>]) -> PyResult<bool> {
    if types.is_empty() {
        return Ok(true);
    }
    for ty in types {
        if obj.is_instance(ty.as_any())? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn collect_matching(
    node: &Bound<'_, Node>,
    types: &[Bound<'_, PyType>],
    out: &mut Vec<Py<PyAny>>,
    py: Python<'_>,
) -> PyResult<()> {
    if matches_types(node.as_any(), types)? {
        out.push(node.clone().into_any().unbind());
    }
    for child in node.get().child_nodes(py)? {
        collect_matching(child.bind(py), types, out, py)?;
    }
    Ok(())
}

pub(crate) fn find_nodes(
    root: &Bound<'_, Node>,
    node_types: &Bound<'_, PyTuple>,
    py: Python<'_>,
) -> PyResult<Py<PythonIter>> {
    let types = extract_node_types(node_types, py)?;
    let mut out = Vec::new();
    collect_matching(root, &types, &mut out, py)?;
    Py::new(py, PythonIter::new(out))
}
