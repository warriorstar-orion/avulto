use dreammaker::objtree::NodeIndex;
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods, types::PyTuple};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

use crate::{
    dme::{Dme, SourceLoc, type_def::PythonIter},
    path::TypePath,
};

/// A representation of a proc declaration argument.
#[gen_stub_pyclass]
#[pyclass(from_py_object, module = "avulto")]
#[derive(Clone)]
pub struct ProcArg {
    /// The argument name.
    #[pyo3(get)]
    pub arg_name: String,
    /// The argument type, if available.
    #[pyo3(get)]
    pub arg_type: Option<TypePath>,
}

#[gen_stub_pymethods]
#[pymethods]
impl ProcArg {
    fn __str__(&self) -> PyResult<String> {
        self.__repr__()
    }

    fn __repr__(&self) -> PyResult<String> {
        match &self.arg_type {
            Some(p) => Ok(format!("{}/{}", p, self.arg_name)),
            None => Ok(self.arg_name.to_string()),
        }
    }
}

/// A single proc declaration.
#[gen_stub_pyclass]
#[pyclass(module = "avulto")]
pub struct ProcDef {
    pub dme: Py<Dme>,
    /// The type path the proc is declared on.
    #[pyo3(get)]
    pub type_path: TypePath,
    /// The name of the proc.
    #[pyo3(get)]
    pub name: String,
    #[pyo3(get)]
    pub args: Vec<ProcArg>,

    pub(crate) type_index: NodeIndex,
    pub(crate) proc_index: usize,
    /// The source location of the proc declaration.
    #[pyo3(get)]
    pub(crate) source_loc: SourceLoc,
}

#[gen_stub_pymethods]
#[pymethods]
impl ProcDef {
    fn __str__(&self) -> PyResult<String> {
        self.__repr__()
    }

    /// The DM path of this proc (e.g. ``/proc/foo`` or ``/obj/bar/proc/baz``).
    #[getter]
    pub fn path(&self) -> String {
        if self.type_path.abs == "/" {
            format!("/proc/{}", self.name)
        } else {
            format!("{}/proc/{}", self.type_path.rel, self.name)
        }
    }

    fn __repr__(&self) -> PyResult<String> {
        Ok(format!("<Proc {}>", self.path()))
    }

    /// Walk this proc's AST with *walker*.
    ///
    /// For each node class ``X`` in `ast.Node`, *walker* may define
    /// ``visit_X(node, source_loc)``; it is called with the node and its
    /// `SourceLoc`. Undefined methods are skipped. As with `ast.NodeVisitor`, the
    /// children of a node handled by a custom visitor are not visited.
    pub fn walk(&self, walker: &Bound<PyAny>, py: Python<'_>) -> PyResult<()> {
        let dme = self.dme.borrow(py);
        Dme::walk_proc(
            &dme,
            self.type_index,
            self.name.clone(),
            walker,
            self.proc_index,
            py,
        )
    }

    /// Return a pre-order iterator over AST nodes in this proc matching any of
    /// *node_types*. If no types are given, yields all nodes.
    #[pyo3(signature = (*node_types))]
    #[gen_stub(override_return_type(
        type_repr = "collections.abc.Iterator[ast.Node]",
        imports = ("collections.abc")
    ))]
    pub fn find(
        &self,
        #[gen_stub(override_type(
            type_repr = "builtins.type[ast.Node]",
            imports = ("builtins")
        ))]
        node_types: &Bound<'_, PyTuple>,
        py: Python<'_>,
    ) -> PyResult<Py<PythonIter>> {
        let dme = self.dme.borrow(py);
        dme.find_in_proc(self.type_index, &self.name, self.proc_index, node_types, py)
    }
}
