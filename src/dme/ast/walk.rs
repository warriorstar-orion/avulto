use pyo3::{
    Bound, IntoPyObject, PyAny, PyResult, Python,
    call::PyCallArgs,
    exceptions::PyAttributeError,
    types::{PyAnyMethods, PyString},
};

use crate::dme::{Dme, SourceLoc};

use super::{Node, node::visit_constant};

pub(super) fn try_visit<'py>(
    walker: &Bound<'py, PyAny>,
    method_name: &Bound<'py, PyString>,
    args: impl PyCallArgs<'py>,
) -> PyResult<bool> {
    match walker.getattr(method_name) {
        Ok(method) => {
            method.call1(args)?;
            Ok(true)
        }
        Err(err) if err.is_instance_of::<PyAttributeError>(walker.py()) => Ok(false),
        Err(err) => Err(err),
    }
}

fn walk_children(
    node: &Node,
    dme: &Bound<Dme>,
    walker: &Bound<PyAny>,
    py: Python<'_>,
) -> PyResult<()> {
    for child in node.child_nodes(py)? {
        Node::walk(child.bind(py), dme, walker, py)?;
    }
    Ok(())
}

impl Node {
    pub fn walk(
        self_: &Bound<Self>,
        dme: &Bound<Dme>,
        walker: &Bound<PyAny>,
        py: Python<'_>,
    ) -> PyResult<()> {
        let node = self_.get();

        match node {
            Node::Vars { .. } => return walk_children(node, dme, walker, py),
            Node::Constant { constant, .. } => return visit_constant(constant, walker),
            Node::InterpString {
                first,
                token_pairs,
                source_loc,
            } => {
                if !try_visit(
                    walker,
                    pyo3::intern!(py, "visit_InterpString"),
                    (self_, source_loc.clone()),
                )? {
                    visit_constant(first, walker)?;
                    for (expr, s) in token_pairs {
                        if let Some(tuple_expr) = expr {
                            Node::walk(tuple_expr.bind(py), dme, walker, py)?;
                        }
                        visit_constant(s.get(), walker)?;
                    }
                }
                return Ok(());
            }
            Node::ForList {
                name,
                in_list,
                block,
                source_loc,
                var_type,
            } => {
                if !try_visit(
                    walker,
                    pyo3::intern!(py, "visit_ForList"),
                    (self_, source_loc.clone()),
                )? {
                    let loop_decl = Node::Var {
                        name: name.clone_ref(py),
                        value: None,
                        declared_type: var_type.clone(),
                        source_loc: SourceLoc::builtin(),
                    };
                    Node::walk(&loop_decl.into_pyobject(py)?, dme, walker, py)?;
                    if let Some(in_list_expr) = in_list {
                        Node::walk(in_list_expr.bind(py), dme, walker, py)?;
                    }
                    for stmt in block {
                        Node::walk(stmt.bind(py), dme, walker, py)?;
                    }
                }
                return Ok(());
            }
            Node::ForKeyValue {
                var_type,
                key,
                value,
                in_list,
                block,
                source_loc,
            } => {
                if !try_visit(
                    walker,
                    pyo3::intern!(py, "visit_ForKeyValue"),
                    (self_, source_loc.clone()),
                )? {
                    let keydecl = Node::Var {
                        name: key.clone_ref(py),
                        value: None,
                        declared_type: var_type.clone(),
                        source_loc: SourceLoc::builtin(),
                    };
                    let valuedecl = Node::Var {
                        name: value.clone_ref(py),
                        value: None,
                        declared_type: None,
                        source_loc: SourceLoc::builtin(),
                    };
                    Node::walk(&keydecl.into_pyobject(py)?, dme, walker, py)?;
                    Node::walk(&valuedecl.into_pyobject(py)?, dme, walker, py)?;
                    if let Some(in_list_expr) = in_list {
                        Node::walk(in_list_expr.bind(py), dme, walker, py)?;
                    }
                    for stmt in block {
                        Node::walk(stmt.bind(py), dme, walker, py)?;
                    }
                }
                return Ok(());
            }
            _ => {}
        }

        let method_name = match node {
            Node::Crash { .. } => pyo3::intern!(py, "visit_Crash"),
            Node::Return { .. } => pyo3::intern!(py, "visit_Return"),
            Node::Throw { .. } => pyo3::intern!(py, "visit_Throw"),
            Node::Del { .. } => pyo3::intern!(py, "visit_Del"),
            Node::Break { .. } => pyo3::intern!(py, "visit_Break"),
            Node::While { .. } => pyo3::intern!(py, "visit_While"),
            Node::DoWhile { .. } => pyo3::intern!(py, "visit_DoWhile"),
            Node::If { .. } => pyo3::intern!(py, "visit_If"),
            Node::ForInfinite { .. } => pyo3::intern!(py, "visit_ForInfinite"),
            Node::ForLoop { .. } => pyo3::intern!(py, "visit_ForLoop"),
            Node::ForRange { .. } => pyo3::intern!(py, "visit_ForRange"),
            Node::Var { .. } => pyo3::intern!(py, "visit_Var"),
            Node::Setting { .. } => pyo3::intern!(py, "visit_Setting"),
            Node::Spawn { .. } => pyo3::intern!(py, "visit_Spawn"),
            Node::Continue { .. } => pyo3::intern!(py, "visit_Continue"),
            Node::Goto { .. } => pyo3::intern!(py, "visit_Goto"),
            Node::Label { .. } => pyo3::intern!(py, "visit_Label"),
            Node::TryCatch { .. } => pyo3::intern!(py, "visit_TryCatch"),
            Node::Switch { .. } => pyo3::intern!(py, "visit_Switch"),
            Node::SwitchCase { .. } => pyo3::intern!(py, "visit_SwitchCase"),
            Node::Prefab { .. } => pyo3::intern!(py, "visit_Prefab"),
            Node::NewPrefab { .. } => pyo3::intern!(py, "visit_NewPrefab"),
            Node::Identifier { .. } => pyo3::intern!(py, "visit_Identifier"),
            Node::List { .. } => pyo3::intern!(py, "visit_List"),
            Node::BinaryOp { .. } => pyo3::intern!(py, "visit_BinaryOp"),
            Node::AssignOp { .. } => pyo3::intern!(py, "visit_AssignOp"),
            Node::TernaryOp { .. } => pyo3::intern!(py, "visit_TernaryOp"),
            Node::Locate { .. } => pyo3::intern!(py, "visit_Locate"),
            Node::Index { .. } => pyo3::intern!(py, "visit_Index"),
            Node::Field { .. } => pyo3::intern!(py, "visit_Field"),
            Node::StaticField { .. } => pyo3::intern!(py, "visit_StaticField"),
            Node::Call { .. } => pyo3::intern!(py, "visit_Call"),
            Node::SelfCall { .. } => pyo3::intern!(py, "visit_SelfCall"),
            Node::ParentCall { .. } => pyo3::intern!(py, "visit_ParentCall"),
            Node::UnaryOp { .. } => pyo3::intern!(py, "visit_UnaryOp"),
            Node::ProcReference { .. } => pyo3::intern!(py, "visit_ProcReference"),
            Node::ExternalCall { .. } => pyo3::intern!(py, "visit_ExternalCall"),
            Node::NewMiniExpr { .. } => pyo3::intern!(py, "visit_NewMiniExpr"),
            Node::NewImplicit { .. } => pyo3::intern!(py, "visit_NewImplicit"),
            Node::DynamicCall { .. } => pyo3::intern!(py, "visit_DynamicCall"),
            Node::Input { .. } => pyo3::intern!(py, "visit_Input"),
            Node::Pick { .. } => pyo3::intern!(py, "visit_Pick"),
            Node::ProcMacro { .. } => pyo3::intern!(py, "visit_ProcMacro"),
            Node::TypeMacro { .. } => pyo3::intern!(py, "visit_TypeMacro"),
            Node::ImpliedTypeMacro { .. } => pyo3::intern!(py, "visit_ImpliedTypeMacro"),
            Node::As { .. } => pyo3::intern!(py, "visit_As"),
            Node::GlobalIdent { .. } => pyo3::intern!(py, "visit_GlobalIdent"),
            Node::GlobalCall { .. } => pyo3::intern!(py, "visit_GlobalCall"),
            Node::Vars { .. }
            | Node::Constant { .. }
            | Node::InterpString { .. }
            | Node::ForList { .. }
            | Node::ForKeyValue { .. } => return Ok(()),
        };

        if !try_visit(walker, method_name, (self_, node.get_source_loc().clone()))? {
            walk_children(node, dme, walker, py)?;
        }

        Ok(())
    }
}
