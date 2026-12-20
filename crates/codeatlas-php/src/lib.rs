//! A small syntactic extractor. It never executes PHP or loads dependencies.

use anyhow::{Context, Result};
use serde::Serialize;
use tree_sitter::{Node, Parser, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolKind {
    Class,
    Interface,
    Trait,
    Enum,
    Function,
    Method,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Symbol {
    pub kind: SymbolKind,
    pub name: String,
    pub qualified_name: String,
    /// One-based source line. Byte offsets are zero-based, end-exclusive.
    pub line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub has_syntax_errors: bool,
    pub symbols: Vec<Symbol>,
}

pub struct PhpParser {
    parser: Parser,
}

impl PhpParser {
    pub fn new() -> Result<Self> {
        let mut parser = Parser::new();
        let language: tree_sitter::Language = tree_sitter_php::LANGUAGE_PHP.into();
        parser.set_language(&language).context("load PHP grammar")?;
        Ok(Self { parser })
    }

    pub fn parse(&mut self, source: &str) -> Result<Tree> {
        self.parser
            .parse(source, None)
            .context("PHP parsing returned no tree")
    }

    pub fn analyze(&mut self, source: &str) -> Result<Analysis> {
        let tree = self.parse(source)?;
        let root = tree.root_node();
        let mut symbols = Vec::new();
        let mut namespace = String::new();
        let mut cursor = root.walk();

        // A semicolon namespace changes the scope of subsequent root siblings.
        // A brace namespace scopes only its own body.
        for child in root.named_children(&mut cursor) {
            if child.kind() == "namespace_definition" {
                let name = field_text(child, "name", source).unwrap_or("");
                if let Some(body) = child.child_by_field_name("body") {
                    collect(body, source, name, None, &mut symbols);
                } else {
                    namespace = name.to_owned();
                }
            } else {
                collect(child, source, &namespace, None, &mut symbols);
            }
        }

        Ok(Analysis {
            has_syntax_errors: root.has_error(),
            symbols,
        })
    }
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    let child = node.child_by_field_name(field)?;
    if child.is_missing() || child.has_error() {
        return None;
    }
    child
        .utf8_text(source.as_bytes())
        .ok()
        .filter(|s| !s.is_empty())
}

fn qualify(namespace: &str, name: &str) -> String {
    if namespace.is_empty() {
        format!("\\{name}")
    } else {
        format!("\\{namespace}\\{name}")
    }
}

fn symbol_kind(node: Node<'_>) -> Option<SymbolKind> {
    match node.kind() {
        "class_declaration" => Some(SymbolKind::Class),
        "interface_declaration" => Some(SymbolKind::Interface),
        "trait_declaration" => Some(SymbolKind::Trait),
        "enum_declaration" => Some(SymbolKind::Enum),
        "function_definition" => Some(SymbolKind::Function),
        "method_declaration" => Some(SymbolKind::Method),
        _ => None,
    }
}

fn collect(
    root: Node<'_>,
    source: &str,
    namespace: &str,
    class: Option<&str>,
    symbols: &mut Vec<Symbol>,
) {
    // An explicit stack avoids Rust call-stack growth on deeply nested syntax.
    let mut pending = vec![(root, class.map(str::to_owned))];
    while let Some((node, owner)) = pending.pop() {
        let mut descendant_owner = owner.clone();
        if node.kind() == "anonymous_class" {
            descendant_owner = None;
        }
        if let Some(kind) = symbol_kind(node) {
            if let Some(name) = field_text(node, "name", source) {
                let qualified_name = match kind {
                    SymbolKind::Method => owner.as_ref().map(|c| format!("{c}::{name}")),
                    _ => Some(qualify(namespace, name)),
                };
                if let Some(qualified_name) = qualified_name {
                    if matches!(
                        kind,
                        SymbolKind::Class
                            | SymbolKind::Interface
                            | SymbolKind::Trait
                            | SymbolKind::Enum
                    ) {
                        descendant_owner = Some(qualified_name.clone());
                    }
                    symbols.push(Symbol {
                        kind,
                        name: name.to_owned(),
                        qualified_name,
                        line: node.start_position().row + 1,
                        start_byte: node.start_byte(),
                        end_byte: node.end_byte(),
                    });
                }
            }
        }
        // Reverse insertion preserves source order when popping the stack.
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        pending.extend(
            children
                .into_iter()
                .rev()
                .map(|child| (child, descendant_owner.clone())),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analyze(source: &str) -> Analysis {
        PhpParser::new().unwrap().analyze(source).unwrap()
    }

    #[test]
    fn extracts_namespaced_class_and_method() {
        let report = analyze("<?php namespace Demo; class Cart { public function total() {} }");
        assert!(!report.has_syntax_errors);
        assert_eq!(report.symbols.len(), 2);
        assert_eq!(report.symbols[0].qualified_name, "\\Demo\\Cart");
        assert_eq!(report.symbols[1].qualified_name, "\\Demo\\Cart::total");
        assert_eq!(report.symbols[1].kind, SymbolKind::Method);
    }

    #[test]
    fn understands_multiple_namespaces() {
        let report = analyze("<?php namespace A { function one() {} } namespace B { class Two {} } namespace { function global_fn() {} }");
        assert!(!report.has_syntax_errors);
        let names: Vec<_> = report
            .symbols
            .iter()
            .map(|s| s.qualified_name.as_str())
            .collect();
        assert_eq!(names, ["\\A\\one", "\\B\\Two", "\\global_fn"]);
    }

    #[test]
    fn extracts_class_like_types() {
        let report = analyze("<?php interface Schema {} trait Log {} enum State { case Ready; }");
        let kinds: Vec<_> = report.symbols.iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            [SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Enum]
        );
    }

    #[test]
    fn flags_bad_syntax() {
        assert!(analyze("<?php function broken( {").has_syntax_errors);
    }

    #[test]
    fn records_byte_range_and_line() {
        let source = "<?php\n// sample\nfunction hello() {}";
        let report = analyze(source);
        let symbol = &report.symbols[0];
        assert_eq!(symbol.line, 3);
        assert_eq!(
            &source[symbol.start_byte..symbol.end_byte],
            "function hello() {}"
        );
    }

    #[test]
    fn ignores_anonymous_class_methods() {
        let report = analyze(
            "<?php class Outer { function build() { return new class { function hidden() {} }; } }",
        );
        assert!(!report.has_syntax_errors);
        assert_eq!(report.symbols.len(), 2);
        assert!(!report.symbols.iter().any(|s| s.name == "hidden"));
    }
}
