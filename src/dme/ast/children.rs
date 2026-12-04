use pyo3::{Py, PyResult, Python};

use super::Node;

impl Node {
    pub(crate) fn child_nodes(&self, py: Python<'_>) -> PyResult<Vec<Py<Node>>> {
        let mut out = Vec::new();
        match self {
            Node::Crash { expr, .. } => {
                if let Some(expr) = expr {
                    out.push(expr.clone_ref(py));
                }
            }
            Node::Return { retval, .. } => {
                if let Some(expr) = retval {
                    out.push(expr.clone_ref(py));
                }
            }
            Node::Throw { expr, .. } => {
                out.push(expr.clone_ref(py));
            }
            Node::Del { expr, .. } => {
                out.push(expr.clone_ref(py));
            }
            Node::Break { label, .. } => {
                if let Some(expr) = label {
                    out.push(expr.clone_ref(py));
                }
            }
            Node::While {
                condition, block, ..
            } => {
                out.push(condition.clone_ref(py));
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::DoWhile {
                condition, block, ..
            } => {
                out.push(condition.clone_ref(py));
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::If {
                if_arms, else_arm, ..
            } => {
                for (cond, block) in if_arms {
                    out.push(cond.clone_ref(py));
                    for node in block {
                        out.push(node.clone_ref(py));
                    }
                }
                if let Some(else_arm) = else_arm {
                    for node in else_arm {
                        out.push(node.clone_ref(py));
                    }
                }
            }
            Node::ForInfinite { block, .. } => {
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::ForList {
                name,
                in_list,
                block,
                ..
            } => {
                out.push(name.clone_ref(py));
                if let Some(in_list) = in_list {
                    out.push(in_list.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::ForLoop {
                init,
                test,
                inc,
                block,
                ..
            } => {
                if let Some(init) = init {
                    out.push(init.clone_ref(py));
                }
                if let Some(test) = test {
                    out.push(test.clone_ref(py));
                }
                if let Some(inc) = inc {
                    out.push(inc.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::ForRange {
                name,
                start,
                end,
                step,
                block,
                ..
            } => {
                out.push(name.clone_ref(py));
                out.push(start.clone_ref(py));
                out.push(end.clone_ref(py));
                if let Some(step) = step {
                    out.push(step.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::Var { name, value, .. } => {
                out.push(name.clone_ref(py));
                if let Some(value) = value {
                    out.push(value.clone_ref(py));
                }
            }
            Node::Vars { vars, .. } => {
                for var in vars {
                    out.push(var.clone_ref(py));
                }
            }
            Node::Setting { name, value, .. } => {
                out.push(name.clone_ref(py));
                out.push(value.clone_ref(py));
            }
            Node::Spawn { delay, block, .. } => {
                if let Some(delay) = delay {
                    out.push(delay.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::Continue { name, .. } => {
                if let Some(name) = name {
                    out.push(name.clone_ref(py));
                }
            }
            Node::Goto { label, .. } => {
                out.push(label.clone_ref(py));
            }
            Node::Label { name, block, .. } => {
                out.push(name.clone_ref(py));
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::TryCatch {
                try_block,
                catch_params,
                catch_block,
                ..
            } => {
                for node in try_block {
                    out.push(node.clone_ref(py));
                }
                for catch_param_arr in catch_params {
                    for catch_param in catch_param_arr {
                        out.push(catch_param.clone_ref(py));
                    }
                }
                for node in catch_block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::Switch {
                input,
                cases,
                default,
                ..
            } => {
                out.push(input.clone_ref(py));
                for case in cases {
                    out.push(case.clone_ref(py));
                }
                if let Some(default) = default {
                    for node in default {
                        out.push(node.clone_ref(py));
                    }
                }
            }
            Node::SwitchCase {
                exact,
                range,
                block,
                ..
            } => {
                for node in exact {
                    out.push(node.clone_ref(py));
                }
                for (start, end) in range {
                    out.push(start.clone_ref(py));
                    out.push(end.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::ForKeyValue {
                key,
                value,
                in_list,
                block,
                ..
            } => {
                out.push(key.clone_ref(py));
                out.push(value.clone_ref(py));
                if let Some(in_list) = in_list {
                    out.push(in_list.clone_ref(py));
                }
                for node in block {
                    out.push(node.clone_ref(py));
                }
            }
            Node::Constant { .. }
            | Node::Identifier { .. }
            | Node::ProcMacro { .. }
            | Node::TypeMacro { .. }
            | Node::ImpliedTypeMacro { .. }
            | Node::As { .. }
            | Node::GlobalIdent { .. } => {}
            Node::List { list, .. } => {
                let dmlist = list.borrow(py);
                for i in 0..dmlist.keys.len() {
                    if let Some(k) = dmlist.keys.get(i) {
                        if let Ok(k_node) = k.cast_bound::<Node>(py) {
                            out.push(k_node.clone().unbind());
                        }
                    }
                    if let Some(v) = dmlist.vals.get(i) {
                        if let Ok(v_node) = v.cast_bound::<Node>(py) {
                            out.push(v_node.clone().unbind());
                        }
                    }
                }
            }
            Node::BinaryOp { lhs, rhs, .. } | Node::AssignOp { lhs, rhs, .. } => {
                out.push(lhs.clone_ref(py));
                out.push(rhs.clone_ref(py));
            }
            Node::TernaryOp {
                cond,
                if_expr,
                else_expr,
                ..
            } => {
                out.push(cond.clone_ref(py));
                out.push(if_expr.clone_ref(py));
                out.push(else_expr.clone_ref(py));
            }
            Node::InterpString { token_pairs, .. } => {
                for (expr, _) in token_pairs {
                    if let Some(expr) = expr {
                        out.push(expr.clone_ref(py));
                    }
                }
            }
            Node::Locate { args, in_list, .. } | Node::Input { args, in_list, .. } => {
                for arg in args {
                    out.push(arg.clone_ref(py));
                }
                if let Some(in_list) = in_list {
                    out.push(in_list.clone_ref(py));
                }
            }
            Node::Prefab { vars, .. } => {
                for (_, val) in vars {
                    out.push(val.clone_ref(py));
                }
            }
            Node::Index { expr, index, .. } => {
                out.push(expr.clone_ref(py));
                out.push(index.clone_ref(py));
            }
            Node::Field { expr, field, .. } => {
                if let Some(expr) = expr {
                    out.push(expr.clone_ref(py));
                }
                out.push(field.clone_ref(py));
            }
            Node::StaticField { expr, field, .. } => {
                out.push(expr.clone_ref(py));
                out.push(field.clone_ref(py));
            }
            Node::Call {
                expr, name, args, ..
            } => {
                out.push(expr.clone_ref(py));
                out.push(name.clone_ref(py));
                for arg in args {
                    out.push(arg.clone_ref(py));
                }
            }
            Node::SelfCall { args, .. } | Node::ParentCall { args, .. } => {
                for arg in args {
                    out.push(arg.clone_ref(py));
                }
            }
            Node::UnaryOp { expr, .. } => {
                out.push(expr.clone_ref(py));
            }
            Node::ProcReference { expr, name, .. } => {
                out.push(expr.clone_ref(py));
                out.push(name.clone_ref(py));
            }
            Node::ExternalCall {
                library_name,
                function_name,
                args,
                ..
            } => {
                out.push(library_name.clone_ref(py));
                out.push(function_name.clone_ref(py));
                for arg in args {
                    out.push(arg.clone_ref(py));
                }
            }
            Node::NewMiniExpr { name, fields, .. } => {
                out.push(name.clone_ref(py));
                for field in fields {
                    out.push(field.clone_ref(py));
                }
            }
            Node::NewImplicit { args, .. } => {
                if let Some(args) = args {
                    for arg in args {
                        out.push(arg.clone_ref(py));
                    }
                }
            }
            Node::NewPrefab { prefab, args, .. } => {
                out.push(prefab.clone_ref(py));
                if let Some(args) = args {
                    for arg in args {
                        out.push(arg.clone_ref(py));
                    }
                }
            }
            Node::DynamicCall {
                lib_name,
                proc_name,
                ..
            } => {
                for name in lib_name {
                    out.push(name.clone_ref(py));
                }
                for name in proc_name {
                    out.push(name.clone_ref(py));
                }
            }
            Node::Pick { args, .. } => {
                for (k, v) in args {
                    if let Some(k) = k {
                        out.push(k.clone_ref(py));
                    }
                    out.push(v.clone_ref(py));
                }
            }
            Node::GlobalCall { name, args, .. } => {
                out.push(name.clone_ref(py));
                for arg in args {
                    out.push(arg.clone_ref(py));
                }
            }
        }

        Ok(out)
    }
}
