use pyo3::{Bound, IntoPyObject, Py, PyAny, PyResult, Python, pyclass, pymethods, types::PyTuple};
use pyo3_stub_gen::derive::{gen_stub_pyclass_complex_enum, gen_stub_pymethods};

use crate::{
    dme::{
        SourceLoc,
        ast::{AssignOperator, BinaryOperator, UnaryOperator, walk::try_visit},
        type_def::PythonIter,
    },
    dmlist::DmList,
    path::TypePath,
};

use super::operators::SettingMode;

extern crate dreammaker;

pub type PyCodeBlock = Vec<Py<Node>>;

#[gen_stub_pyclass_complex_enum]
#[pyclass(frozen, from_py_object, module = "avulto.ast")]
#[derive(Clone)]
pub enum Constant {
    Null(),
    Int(i32),
    Float(f32),
    String(String),
    Resource(String),
    TypePath(TypePath),
}

#[gen_stub_pymethods]
#[pymethods]
impl Constant {
    #[getter]
    pub fn get_val(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(match self {
            Constant::Null() => py.None(),
            Constant::Int(i) => i.into_pyobject(py)?.into_any().unbind(),
            Constant::Float(f) => f.into_pyobject(py)?.into_any().unbind(),
            Constant::String(s) => s.into_pyobject(py)?.into_any().unbind(),
            Constant::Resource(s) => s.into_pyobject(py)?.into_any().unbind(),
            Constant::TypePath(p) => p.clone().into_pyobject(py)?.into_any().unbind(),
        })
    }
}

#[gen_stub_pyclass_complex_enum]
#[pyclass(frozen, module = "avulto.ast")]
pub enum Node {
    Crash {
        expr: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    Return {
        retval: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    Throw {
        expr: Py<Node>,
        source_loc: SourceLoc,
    },
    Del {
        expr: Py<Node>,
        source_loc: SourceLoc,
    },
    Break {
        label: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    While {
        condition: Py<Node>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    DoWhile {
        condition: Py<Node>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    If {
        if_arms: Vec<(Py<Node>, PyCodeBlock)>,
        else_arm: Option<PyCodeBlock>,
        source_loc: SourceLoc,
    },
    ForInfinite {
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    ForList {
        var_type: Option<TypePath>,
        name: Py<Node>,
        in_list: Option<Py<Node>>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    ForLoop {
        init: Option<Py<Node>>,
        test: Option<Py<Node>>,
        inc: Option<Py<Node>>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    ForRange {
        name: Py<Node>,
        start: Py<Node>,
        end: Py<Node>,
        step: Option<Py<Node>>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    Var {
        name: Py<Node>,
        value: Option<Py<Node>>,
        declared_type: Option<TypePath>,
        source_loc: SourceLoc,
    },
    Vars {
        vars: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    Setting {
        name: Py<Node>,
        mode: SettingMode,
        value: Py<Node>,
        source_loc: SourceLoc,
    },
    Spawn {
        delay: Option<Py<Node>>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    Continue {
        name: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    Goto {
        label: Py<Node>,
        source_loc: SourceLoc,
    },
    Label {
        name: Py<Node>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    TryCatch {
        try_block: PyCodeBlock,
        catch_params: Vec<Vec<Py<Node>>>,
        catch_block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    Switch {
        input: Py<Node>,
        cases: Vec<Py<Node>>,
        default: Option<PyCodeBlock>,
        source_loc: SourceLoc,
    },
    SwitchCase {
        exact: Vec<Py<Node>>,
        range: Vec<(Py<Node>, Py<Node>)>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    ForKeyValue {
        var_type: Option<TypePath>,
        key: Py<Node>,
        value: Py<Node>,
        in_list: Option<Py<Node>>,
        block: PyCodeBlock,
        source_loc: SourceLoc,
    },
    Constant {
        constant: Constant,
        source_loc: SourceLoc,
    },
    Identifier {
        name: String,
        source_loc: SourceLoc,
    },
    List {
        list: Py<DmList>,
        source_loc: SourceLoc,
    },
    BinaryOp {
        op: BinaryOperator,
        lhs: Py<Node>,
        rhs: Py<Node>,
        source_loc: SourceLoc,
    },
    AssignOp {
        op: AssignOperator,
        lhs: Py<Node>,
        rhs: Py<Node>,
        source_loc: SourceLoc,
    },
    TernaryOp {
        cond: Py<Node>,
        if_expr: Py<Node>,
        else_expr: Py<Node>,
        source_loc: SourceLoc,
    },
    InterpString {
        first: Constant,
        token_pairs: Vec<(Option<Py<Node>>, Py<Constant>)>,
        source_loc: SourceLoc,
    },
    Locate {
        args: Vec<Py<Node>>,
        in_list: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    Prefab {
        path: TypePath,
        vars: Vec<(String, Py<Node>)>,
        source_loc: SourceLoc,
    },
    Index {
        expr: Py<Node>,
        index: Py<Node>,
        source_loc: SourceLoc,
    },
    Field {
        expr: Option<Py<Node>>,
        field: Py<Node>,
        source_loc: SourceLoc,
    },
    StaticField {
        expr: Py<Node>,
        field: Py<Node>,
        source_loc: SourceLoc,
    },
    Call {
        expr: Py<Node>,
        name: Py<Node>,
        args: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    SelfCall {
        args: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    ParentCall {
        args: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    UnaryOp {
        expr: Py<Node>,
        unary_op: UnaryOperator,
        source_loc: SourceLoc,
    },
    ProcReference {
        expr: Py<Node>,
        name: Py<Node>,
        source_loc: SourceLoc,
    },
    ExternalCall {
        library_name: Py<Node>,
        function_name: Py<Node>,
        args: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    NewMiniExpr {
        name: Py<Node>,
        fields: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    NewImplicit {
        args: Option<Vec<Py<Node>>>,
        source_loc: SourceLoc,
    },
    NewPrefab {
        prefab: Py<Node>,
        args: Option<Vec<Py<Node>>>,
        source_loc: SourceLoc,
    },
    DynamicCall {
        lib_name: Vec<Py<Node>>,
        proc_name: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
    Input {
        args: Vec<Py<Node>>,
        input_type: Option<u32>,
        in_list: Option<Py<Node>>,
        source_loc: SourceLoc,
    },
    Pick {
        args: Vec<(Option<Py<Node>>, Py<Node>)>,
        source_loc: SourceLoc,
    },
    ProcMacro {
        source_loc: SourceLoc,
    },
    TypeMacro {
        source_loc: SourceLoc,
    },
    ImpliedTypeMacro {
        source_loc: SourceLoc,
    },
    As {
        input_type: u32,
        source_loc: SourceLoc,
    },
    GlobalIdent {
        name: String,
        source_loc: SourceLoc,
    },
    GlobalCall {
        name: Py<Node>,
        args: Vec<Py<Node>>,
        source_loc: SourceLoc,
    },
}

impl Node {
    pub fn null(source_loc: SourceLoc, py: Python<'_>) -> PyResult<Py<Self>> {
        Ok(Self::Constant {
            constant: Constant::Null(),
            source_loc,
        }
        .into_pyobject(py)?
        .unbind())
    }

    pub fn ident(ident: String, source_loc: SourceLoc, py: Python<'_>) -> PyResult<Py<Self>> {
        Ok(Self::Identifier {
            name: ident,
            source_loc,
        }
        .into_pyobject(py)?
        .unbind())
    }

    pub fn string(string: String, source_loc: SourceLoc, py: Python<'_>) -> PyResult<Py<Self>> {
        Ok(Self::Constant {
            constant: Constant::String(string),
            source_loc,
        }
        .into_pyobject(py)?
        .unbind())
    }

    pub(crate) fn get_source_loc(&self) -> &SourceLoc {
        // TODO: Pain
        match self {
            Node::Constant { source_loc, .. } => source_loc,
            Node::Identifier { source_loc, .. } => source_loc,
            Node::List { source_loc, .. } => source_loc,
            Node::BinaryOp { source_loc, .. } => source_loc,
            Node::AssignOp { source_loc, .. } => source_loc,
            Node::TernaryOp { source_loc, .. } => source_loc,
            Node::InterpString { source_loc, .. } => source_loc,
            Node::Locate { source_loc, .. } => source_loc,
            Node::Prefab { source_loc, .. } => source_loc,
            Node::SwitchCase { source_loc, .. } => source_loc,
            Node::Index { source_loc, .. } => source_loc,
            Node::Field { source_loc, .. } => source_loc,
            Node::StaticField { source_loc, .. } => source_loc,
            Node::Call { source_loc, .. } => source_loc,
            Node::SelfCall { source_loc, .. } => source_loc,
            Node::ParentCall { source_loc, .. } => source_loc,
            Node::UnaryOp { source_loc, .. } => source_loc,
            Node::ProcReference { source_loc, .. } => source_loc,
            Node::ExternalCall { source_loc, .. } => source_loc,
            Node::NewMiniExpr { source_loc, .. } => source_loc,
            Node::NewImplicit { source_loc, .. } => source_loc,
            Node::NewPrefab { source_loc, .. } => source_loc,
            Node::DynamicCall { source_loc, .. } => source_loc,
            Node::Input { source_loc, .. } => source_loc,
            Node::Pick { source_loc, .. } => source_loc,
            Node::ProcMacro { source_loc } => source_loc,
            Node::TypeMacro { source_loc } => source_loc,
            Node::ImpliedTypeMacro { source_loc } => source_loc,
            Node::As { source_loc, .. } => source_loc,
            Node::GlobalCall { source_loc, .. } => source_loc,
            Node::GlobalIdent { source_loc, .. } => source_loc,
            Node::Crash { source_loc, .. } => source_loc,
            Node::Return { source_loc, .. } => source_loc,
            Node::Throw { source_loc, .. } => source_loc,
            Node::Del { source_loc, .. } => source_loc,
            Node::Break { source_loc, .. } => source_loc,
            Node::While { source_loc, .. } => source_loc,
            Node::DoWhile { source_loc, .. } => source_loc,
            Node::If { source_loc, .. } => source_loc,
            Node::ForInfinite { source_loc, .. } => source_loc,
            Node::ForList { source_loc, .. } => source_loc,
            Node::ForLoop { source_loc, .. } => source_loc,
            Node::ForRange { source_loc, .. } => source_loc,
            Node::Var { source_loc, .. } => source_loc,
            Node::Vars { source_loc, .. } => source_loc,
            Node::Setting { source_loc, .. } => source_loc,
            Node::Spawn { source_loc, .. } => source_loc,
            Node::Continue { source_loc, .. } => source_loc,
            Node::Goto { source_loc, .. } => source_loc,
            Node::Label { source_loc, .. } => source_loc,
            Node::TryCatch { source_loc, .. } => source_loc,
            Node::Switch { source_loc, .. } => source_loc,
            Node::ForKeyValue { source_loc, .. } => source_loc,
        }
    }
}

pub fn visit_constant(constant: &Constant, walker: &Bound<PyAny>) -> PyResult<()> {
    try_visit(
        walker,
        pyo3::intern!(walker.py(), "visit_Constant"),
        (constant.clone(),),
    )?;
    Ok(())
}

#[gen_stub_pymethods]
#[pymethods]
impl Node {
    /// The source location of this AST node.
    #[getter]
    pub fn source_loc(&self) -> SourceLoc {
        self.get_source_loc().clone()
    }

    /// Return the direct child nodes of this node.
    pub fn children(&self, py: Python<'_>) -> PyResult<Vec<Py<Node>>> {
        self.child_nodes(py)
    }

    /// Return a pre-order iterator over this node and its descendants matching
    /// any of *node_types*. If no types are given, yields all nodes.
    #[pyo3(signature = (*node_types))]
    #[gen_stub(override_return_type(
    type_repr = "collections.abc.Iterator[Node]",
    imports = ("collections.abc")
    ))]
    pub fn find(
        self_: &Bound<'_, Self>,
        #[gen_stub(override_type(type_repr = "builtins.type[Node]", imports = ("builtins")))]
        node_types: &Bound<'_, PyTuple>,
        py: Python<'_>,
    ) -> PyResult<Py<PythonIter>> {
        super::find::find_nodes(self_, node_types, py)
    }

    fn __str__(&self, py: Python<'_>) -> PyResult<String> {
        match self {
            Node::Identifier { name, .. } => Ok(name.clone()),
            _ => self.__repr__(py),
        }
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        match self {
            Node::Crash { expr, .. } => Ok(format!("<Crash {:?}>", expr)),
            Node::Return { retval, .. } => Ok(format!(
                "<Return {}>",
                retval
                    .as_ref()
                    .map_or(py.None(), |f| f.clone_ref(py).into_any())
            )),
            Node::Throw { expr, .. } => Ok(format!("<Throw {:?}>", expr)),
            Node::Del { expr, .. } => Ok(format!("<Del {:?}>", expr)),
            Node::Break { label, .. } => Ok(format!("<Break {:?}>", label)),
            Node::While { condition, .. } => Ok(format!("<While {} ...>", condition)),
            Node::DoWhile { condition, .. } => Ok(format!("<DoWhile {} ...>", condition)),
            Node::If { .. } => Ok("<If ...>".to_string()),
            Node::ForInfinite { .. } => Ok("<ForInfinite ...>".to_string()),
            Node::ForList { .. } => Ok("<ForList ...>".to_string()),
            Node::ForLoop { .. } => Ok("<ForLoop ...>".to_string()),
            Node::ForRange { .. } => Ok("<ForRange ...>".to_string()),
            Node::Var {
                name,
                declared_type,
                ..
            } => {
                if let Some(path) = declared_type {
                    return Ok(format!("<Var var{}/{} ...>", path.rel, name));
                }
                Ok(format!("<Var var/{} ...>", name))
            }
            Node::Vars { .. } => Ok("<Vars ...>".to_string()),
            Node::Setting { name, .. } => Ok(format!("<Setting {} ...>", name)),
            Node::Spawn { .. } => Ok("<Spawn ...>".to_string()),
            Node::Continue { name, .. } => Ok(format!("<Continue {:?}>", name)),
            Node::Goto { label, .. } => Ok(format!("<Goto {}>", label)),
            Node::Label { name, .. } => Ok(format!("<Label {} ...>", name)),
            Node::TryCatch { .. } => Ok("<TryCatch ...>".to_string()),
            Node::Switch { input, .. } => Ok(format!("<Switch {} ...>", input)),
            Node::ForKeyValue { .. } => Ok("<ForKeyValue ...>".to_string()),
            Node::Constant { constant, .. } => Ok(format!("<Constant {}>", constant.get_val(py)?)),
            Node::Identifier { name, .. } => Ok(format!("<Identifier {}>", name)),
            Node::List { list, .. } => Ok(format!("{}", list)),
            Node::BinaryOp { op, lhs, rhs, .. } => {
                Ok(format!("<BinaryOp {} {:?} {}>", lhs, op, rhs))
            }
            Node::AssignOp { op, lhs, rhs, .. } => {
                Ok(format!("<AssignOp {} {:?} {}>", lhs, op, rhs))
            }
            Node::TernaryOp { cond, .. } => Ok(format!("<TernaryOp {} ...>", cond)),
            Node::InterpString { .. } => Ok("<InterpString ...>".to_string()),
            Node::Locate { .. } => Ok("<Locate ...>".to_string()),
            Node::Prefab { path, .. } => Ok(format!("<Prefab {}>", path.rel)),
            Node::SwitchCase { .. } => Ok("<SwitchCase ...>".to_string()),
            Node::Index { expr, index, .. } => Ok(format!("<Index {}[{}]>", expr, index)),
            Node::Field { expr: _, field, .. } => Ok(format!("<Field {}>", field)),
            Node::StaticField { expr, field, .. } => {
                Ok(format!("<StaticField {}::{}>", expr, field))
            }
            Node::Call { expr, name, .. } => Ok(format!("<Call {}.{}(...)>", expr, name)),
            Node::SelfCall { .. } => Ok("<SelfCall ...>".to_string()),
            Node::ParentCall { .. } => Ok("<ParentCall ...>".to_string()),
            Node::UnaryOp { expr, unary_op, .. } => {
                Ok(format!("<UnaryOp {:?} {}>", unary_op, expr))
            }
            Node::ProcReference { expr, name, .. } => {
                Ok(format!("<ProcReference {}.{}>", expr, name))
            }
            Node::ExternalCall {
                library_name,
                function_name,
                ..
            } => Ok(format!(
                "<ExternalCall {},{}(...)>",
                library_name, function_name
            )),
            Node::NewMiniExpr { name, .. } => Ok(format!("<NewMiniExpr {} ...>", name)),
            Node::NewImplicit { .. } => Ok("<NewImplicit ...>".to_string()),
            Node::NewPrefab { prefab, .. } => Ok(format!("<NewPrefab {} ...>", prefab)),
            Node::DynamicCall {
                lib_name,
                proc_name,
                ..
            } => Ok(format!("<DynamicCall ({:?})({:?})>", lib_name, proc_name)),
            Node::Input { input_type, .. } => Ok(format!("<Input {:?} ...>", input_type)),
            Node::Pick { .. } => Ok("<Pick ...>".to_string()),
            Node::ProcMacro { .. } => Ok("<__PROC__>".to_string()),
            Node::TypeMacro { .. } => Ok("<__TYPE__>".to_string()),
            Node::ImpliedTypeMacro { .. } => Ok("<__IMPLIED_TYPE__>".to_string()),
            Node::As { input_type, .. } => Ok(format!("<As {:?}>", input_type)),
            Node::GlobalCall { .. } => Ok("<GlobalCall>".to_string()),
            Node::GlobalIdent { .. } => Ok("<GlobalIdent>".to_string()),
        }
    }
}
