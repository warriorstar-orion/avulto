use pyo3::{
    Bound, PyResult, Python, pymodule,
    types::{PyModule, PyModuleMethods},
};

pub mod children;
pub mod find;
pub mod node;
pub mod operators;
pub mod parse_expr;
pub mod parse_stmt;
pub mod prefab;
pub mod walk;
pub use node::Node;
pub use operators::{AssignOperator, BinaryOperator, SettingMode, UnaryOperator};
pub use prefab::Prefab;

#[pymodule]
pub fn ast(_py: Python, m: &Bound<PyModule>) -> PyResult<()> {
    m.add_class::<UnaryOperator>()?;
    m.add_class::<AssignOperator>()?;
    m.add_class::<SettingMode>()?;
    m.add_class::<BinaryOperator>()?;
    m.add_class::<Node>()?;
    m.add_class::<Prefab>()?;
    Ok(())
}
