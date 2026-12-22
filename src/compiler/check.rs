//! Structural check of deserialized expressions.
//!
//! `compile` only builds trees the evaluator can walk without failing. Serialized
//! data may be damaged or edited by hand, so the same guarantees are checked
//! again before it becomes a [`CompiledExpr`].

use crate::compiler::ir::{CompiledExpr, CompiledNode};
use crate::eval::functions;

/// The serialized form of [`CompiledExpr`], not yet checked.
#[derive(serde::Deserialize)]
pub(crate) struct UncheckedExpr {
    root: CompiledNode,
    argument_names: Vec<String>,
    is_complex: bool,
}

impl TryFrom<UncheckedExpr> for CompiledExpr {
    type Error = String;

    fn try_from(raw: UncheckedExpr) -> Result<Self, String> {
        let mut checker = Checker {
            argument_count: raw.argument_names.len(),
            loop_count: count_loops(&raw.root),
            enclosing_loops: Vec::new(),
        };
        checker.check(&raw.root)?;
        Ok(CompiledExpr {
            root: raw.root,
            argument_names: raw.argument_names,
            is_complex: raw.is_complex,
        })
    }
}

struct Checker {
    argument_count: usize,
    /// Sums and products in the whole tree. `compile` numbers their index slots
    /// from zero, so a slot at or above this count cannot be genuine.
    loop_count: usize,
    /// Index slots of the sums and products around the current node.
    enclosing_loops: Vec<usize>,
}

impl Checker {
    fn check(&mut self, node: &CompiledNode) -> Result<(), String> {
        match node {
            CompiledNode::Literal(_) | CompiledNode::ComplexLiteral { .. } => Ok(()),
            CompiledNode::Argument(position) => {
                if *position >= self.argument_count {
                    return Err(format!(
                        "argument {position} does not exist, the expression names {}",
                        self.argument_count
                    ));
                }
                Ok(())
            }
            CompiledNode::Index(slot) => {
                if !self.enclosing_loops.contains(slot) {
                    return Err(format!("index {slot} is used outside its sum or product"));
                }
                Ok(())
            }
            CompiledNode::Binary { left, right, .. } => {
                self.check(left)?;
                self.check(right)
            }
            CompiledNode::Unary { operand, .. } => self.check(operand),
            CompiledNode::Function { kind, args } => {
                let expected = functions::arity(*kind);
                if args.len() != expected {
                    return Err(format!(
                        "function {kind:?} expects {expected} args, got {}",
                        args.len()
                    ));
                }
                args.iter().try_for_each(|arg| self.check(arg))
            }
            CompiledNode::Sum { index, body, .. } | CompiledNode::Product { index, body, .. } => {
                if *index >= self.loop_count {
                    return Err(format!(
                        "index {index} is out of range for {} sums and products",
                        self.loop_count
                    ));
                }
                self.enclosing_loops.push(*index);
                self.check(body)?;
                self.enclosing_loops.pop();
                Ok(())
            }
        }
    }
}

fn count_loops(node: &CompiledNode) -> usize {
    match node {
        CompiledNode::Literal(_)
        | CompiledNode::ComplexLiteral { .. }
        | CompiledNode::Argument(_)
        | CompiledNode::Index(_) => 0,
        CompiledNode::Binary { left, right, .. } => count_loops(left) + count_loops(right),
        CompiledNode::Unary { operand, .. } => count_loops(operand),
        CompiledNode::Function { args, .. } => args.iter().map(count_loops).sum(),
        CompiledNode::Sum { body, .. } | CompiledNode::Product { body, .. } => {
            1 + count_loops(body)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn json_of(text: &str) -> String {
        let ast = mathlex::parse_latex(text).unwrap();
        let compiled = crate::compile(&ast, &HashMap::new()).unwrap();
        serde_json::to_string(&compiled).unwrap()
    }

    /// Compile `text`, replace `from` by `to` in its JSON, and read it back.
    fn error_after(text: &str, from: &str, to: &str) -> String {
        let json = json_of(text);
        assert!(json.contains(from), "{from} not in {json}");
        serde_json::from_str::<CompiledExpr>(&json.replace(from, to))
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn compiled_expressions_survive_a_round_trip() {
        for text in [
            r"\sin(x) + y",
            r"\log_{2}(x)",
            r"\sum_{i=1}^{3} \sum_{j=1}^{2} i \cdot j \cdot x",
            r"\sum_{i=1}^{3} i + \prod_{j=1}^{2} j",
        ] {
            let json = json_of(text);
            let back: CompiledExpr = serde_json::from_str(&json).unwrap();
            assert_eq!(serde_json::to_string(&back).unwrap(), json, "{text}");
        }
    }

    #[test]
    fn wrong_argument_count_is_rejected() {
        let err = error_after(r"\sin(x)", r#""args":[{"Argument":0}]"#, r#""args":[]"#);
        assert!(err.contains("function Sin expects 1 args, got 0"), "{err}");
    }

    #[test]
    fn unknown_argument_position_is_rejected() {
        let err = error_after(r"\sin(x)", r#"{"Argument":0}"#, r#"{"Argument":1}"#);
        assert!(err.contains("argument 1 does not exist"), "{err}");
    }

    #[test]
    fn index_outside_its_loop_is_rejected() {
        let err = error_after(r"\sin(x)", r#"{"Argument":0}"#, r#"{"Index":0}"#);
        assert!(err.contains("outside its sum or product"), "{err}");
    }

    #[test]
    fn oversized_loop_slot_is_rejected() {
        let err = error_after(
            r"\sum_{i=1}^{3} x",
            r#""index":0"#,
            r#""index":18446744073709551615"#,
        );
        assert!(err.contains("out of range"), "{err}");
    }
}
