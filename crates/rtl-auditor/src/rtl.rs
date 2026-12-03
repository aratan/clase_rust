//! SystemVerilog parsing adapter.
//!
//! Grammar and preprocessing are delegated to sv-parser. This crate does not
//! implement a second HDL grammar.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use sv_parser::{Locate, RefNode, parse_sv, unwrap_node};

/// A module declaration found in a SystemVerilog source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDecl {
    /// Declared module identifier.
    pub name: String,
}

/// Parse a SystemVerilog file and return its module declarations.
pub fn parse_modules(path: impl AsRef<Path>) -> Result<Vec<ModuleDecl>, String> {
    let path: PathBuf = path.as_ref().to_path_buf();
    let defines = HashMap::new();
    let includes: Vec<PathBuf> = Vec::new();

    let (syntax_tree, _) =
        parse_sv(&path, &defines, &includes, false, false).map_err(|error| format!("{error:?}"))?;

    let mut modules = Vec::new();
    for node in &syntax_tree {
        let module = match node {
            RefNode::ModuleDeclarationAnsi(_) | RefNode::ModuleDeclarationNonansi(_) => {
                unwrap_node!(node.clone(), ModuleIdentifier)
            }
            _ => None,
        };
        let Some(module) = module else {
            continue;
        };

        let Some(identifier_node) = unwrap_node!(module, SimpleIdentifier, EscapedIdentifier)
        else {
            continue;
        };
        let identifier: Option<Locate> = match identifier_node {
            RefNode::SimpleIdentifier(identifier) => Some(identifier.nodes.0.clone()),
            RefNode::EscapedIdentifier(identifier) => Some(identifier.nodes.0.clone()),
            _ => None,
        };
        let Some(identifier) = identifier else {
            continue;
        };

        let Some(name) = syntax_tree.get_str(&identifier) else {
            continue;
        };
        modules.push(ModuleDecl {
            name: name.to_owned(),
        });
    }

    Ok(modules)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::SystemTime};

    #[test]
    fn extracts_ansi_and_nonansi_modules() {
        let unique = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock must be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rtl-auditor-{unique}.sv"));
        fs::write(
            &path,
            "module alpha(input logic clk); endmodule\nmodule beta(clk); input clk; endmodule\n",
        )
        .expect("fixture should be written");

        let modules = parse_modules(&path).expect("valid SystemVerilog should parse");
        let _ = fs::remove_file(&path);

        assert_eq!(
            modules,
            vec![
                ModuleDecl {
                    name: "alpha".into()
                },
                ModuleDecl {
                    name: "beta".into()
                },
            ]
        );
    }
}
