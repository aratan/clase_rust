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
        let declaration = match node {
            RefNode::ModuleDeclarationAnsi(x) => Some(x),
            RefNode::ModuleDeclarationNonansi(x) => Some(x),
            _ => None,
        };
        let Some(declaration) = declaration else {
            continue;
        };

        let Some(identifier_node) = unwrap_node!(declaration, ModuleIdentifier) else {
            continue;
        };
        let identifier: Option<Locate> =
            match unwrap_node!(identifier_node, SimpleIdentifier, EscapedIdentifier) {
                Some(RefNode::SimpleIdentifier(x)) => Some(x.nodes.0.clone()),
                Some(RefNode::EscapedIdentifier(x)) => Some(x.nodes.0.clone()),
                _ => None,
            };

        if let Some(identifier) = identifier {
            let name = syntax_tree
                .get_str(&identifier)
                .map_err(|error| format!("{error:?}"))?
                .to_owned();
            modules.push(ModuleDecl { name });
        }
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
