use dreammaker::constants::{Constant, Pop};
use pyo3::{
    Bound, IntoPyObject, IntoPyObjectExt, Py, PyAny, PyResult, Python, pyclass, pymethods,
    types::{PyAnyMethods, PyBool, PyDict, PyFloat, PyInt, PyList, PyString},
};

use pyo3_stub_gen::derive::gen_stub_pyclass_enum;

use crate::{
    dme::prefab::Prefab,
    dmlist::{DmList, NewCall},
    path::TypePath,
};

/// The directions BYOND uses for atoms and icon states. Each member has the
/// same integer value as the matching BYOND constant, so ``Dir.NORTH == 1``
/// is `True`.
#[gen_stub_pyclass_enum]
#[pyclass(from_py_object, eq, eq_int, ord)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum Dir {
    #[pyo3(name = "NORTH")]
    North = 1,
    #[pyo3(name = "SOUTH")]
    South = 2,
    #[pyo3(name = "EAST")]
    East = 4,
    #[pyo3(name = "WEST")]
    West = 8,
    #[pyo3(name = "NORTHEAST")]
    Northeast = 5,
    #[pyo3(name = "NORTHWEST")]
    Northwest = 9,
    #[pyo3(name = "SOUTHEAST")]
    Southeast = 6,
    #[pyo3(name = "SOUTHWEST")]
    Southwest = 10,
}

#[pymethods]
impl Dir {
    fn __hash__(&self) -> PyResult<u32> {
        Ok(*self as u32)
    }
}

pub fn python_value_to_constant(val: &Bound<PyAny>) -> Option<Constant> {
    Python::attach(|py| {
        if val.is_instance_of::<PyBool>() {
            let val = val.extract::<bool>().ok()?;
            Some(Constant::Float(if val { 1.0 } else { 0.0 }))
        } else if let Ok(int) = val.cast::<PyInt>() {
            Some(Constant::Float(int.extract::<f32>().ok()?))
        } else if let Ok(float) = val.cast::<PyFloat>() {
            Some(Constant::Float(float.extract::<f32>().ok()?))
        } else if let Ok(pystr) = val.cast::<PyString>() {
            Some(Constant::String(pystr.to_string().into()))
        } else if let Ok(pydmlist) = val.cast::<DmList>() {
            let mut r: Vec<(Constant, Option<Constant>)> = vec![];
            let borrowed = pydmlist.borrow();
            for (idx, key) in borrowed.keys.iter().enumerate() {
                r.push((
                    python_value_to_constant(key.bind(py))?,
                    python_value_to_constant(borrowed.vals[idx].bind(py)),
                ));
            }
            let boxed_slice = r.into_boxed_slice();
            Some(Constant::List(boxed_slice))
        } else if let Ok(pypth) = val.cast::<TypePath>() {
            Some(Constant::Prefab(Box::new(Pop {
                path: pypth.borrow().to_tree_path(),
                vars: Default::default(),
            })))
        } else if val.is_none() {
            Some(Constant::Null(None))
        } else {
            None
        }
    })
}

fn arguments_to_dmlist(
    args: &dreammaker::constants::Arguments,
    py: Python<'_>,
) -> PyResult<Py<DmList>> {
    let mut keys: Vec<Py<PyAny>> = vec![];
    let mut vals: Vec<Py<PyAny>> = vec![];

    for arg in args.iter() {
        keys.push(constant_to_python_value(&arg.0)?);
        vals.push(constant_to_python_value(
            &arg.1
                .clone()
                .unwrap_or(dreammaker::constants::Constant::Null(Option::None)),
        )?);
    }

    Py::new(py, DmList { keys, vals })
}

pub fn constant_to_python_value(c: &dreammaker::constants::Constant) -> PyResult<Py<PyAny>> {
    Python::attach(|py| match c {
        Constant::Null(_) => Ok(py.None()),
        Constant::New { type_, args } => {
            let path = type_
                .as_ref()
                .map(|pop| TypePath::from_tree_path(&pop.path));
            let args = args
                .as_ref()
                .map(|a| arguments_to_dmlist(a, py))
                .transpose()?;
            Ok(NewCall { path, args }
                .into_pyobject(py)?
                .into_any()
                .unbind())
        }
        Constant::List(l) => Ok(arguments_to_dmlist(l, py)?.into_any()),
        // TODO: How the fuck do I represent these in plain old Python
        Constant::Call(_, _) => Ok(py.None()),
        Constant::Prefab(p) => {
            if p.vars.is_empty() {
                Ok(TypePath::from_tree_path(&p.path)
                    .into_pyobject(py)?
                    .into_any()
                    .unbind())
            } else {
                let mut out: Vec<Bound<PyDict>> = Vec::new();

                for (k, v) in p.vars.iter() {
                    let var = PyDict::new(py);
                    var.set_item(k.as_str(), constant_to_python_value(v)?)?;
                    out.push(var);
                }
                Ok(Prefab {
                    path: TypePath::from_tree_path(&p.path),
                    vars: PyList::new(py, out)?.into_any().unbind(),
                }
                .into_pyobject(py)?
                .into_any()
                .unbind())
            }
        }
        Constant::String(s) => s.into_py_any(py),
        Constant::Resource(s) => s.into_py_any(py),
        Constant::Float(f) => {
            if f.fract() == 0.0 {
                (*f as i32).into_py_any(py)
            } else {
                f.into_py_any(py)
            }
        }
    })
}
