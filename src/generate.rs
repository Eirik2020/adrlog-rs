//! The reports of `adrlog generate`: a table of contents and a graph.
//!
//! Both are text for stdout, and both follow what adr-tools prints for the
//! same command:
//!
//! - [`toc`] is a Markdown list with a link to the file of every record.
//! - [`graph`] is a Graphviz graph with a node for every record and an edge
//!   for every link between two records.
//!
//! The functions format records that are already loaded. They do not read
//! or write any file.

use crate::adr::{Adr, escape_markdown};
use crate::store::{self, Store};

/// A table of contents in Markdown: one list item per record.
pub fn toc(
    store: &Store,
    adrs: &[Adr],
    intro: Option<&str>,
    outro: Option<&str>,
    link_prefix: &str,
) -> String {
    let mut out = String::from("# Architecture Decision Records\n\n");
    if let Some(intro) = intro {
        out.push_str(&format!("{}\n\n", intro.trim_end()));
    }
    for adr in adrs {
        out.push_str(&format!(
            "* [{}. {}]({link_prefix}{})\n",
            adr.meta.id,
            escape_markdown(&adr.meta.title),
            store.rel_path(adr),
        ));
    }
    if let Some(outro) = outro {
        out.push_str(&format!("\n{}\n", outro.trim_end()));
    }
    out
}

/// The records and the links between them as a Graphviz graph. Each node
/// points to the published page of its record: the file name with
/// `link_extension` in place of `.md`.
pub fn graph(adrs: &[Adr], link_prefix: &str, link_extension: &str) -> String {
    let mut out = String::from("digraph {\n  node [shape=plaintext];\n  subgraph {\n");
    let mut previous = None;
    for adr in adrs {
        let id = adr.meta.id;
        let file_name = adr.file_name();
        let page = file_name.strip_suffix(".md").unwrap_or(&file_name);
        out.push_str(&format!(
            "    _{id} [label=\"{}\"; URL=\"{}\"];\n",
            dot_escape(&format!("{id}. {}", adr.meta.title)),
            dot_escape(&format!("{link_prefix}{page}{link_extension}")),
        ));
        if let Some(previous) = previous {
            out.push_str(&format!(
                "    _{previous} -> _{id} [style=\"dotted\", weight=1];\n"
            ));
        }
        previous = Some(id);
    }
    out.push_str("  }\n");

    for adr in adrs {
        let mut edge = |to: u32, label: &str| {
            if store::find(adrs, to).is_ok() {
                out.push_str(&format!(
                    "  _{} -> _{to} [label=\"{}\", weight=0]\n",
                    adr.meta.id,
                    dot_escape(label)
                ));
            }
        };
        for &old in &adr.meta.supersedes {
            edge(old, "Supersedes");
        }
        // Every link is recorded in both records. As adr-tools does, draw
        // only the forward one: the reverse one ends in "by".
        let forward = adr
            .meta
            .links
            .iter()
            .filter(|(name, _)| !name.to_lowercase().ends_with(" by"));
        for (name, ids) in forward {
            for &to in ids {
                edge(to, name);
            }
        }
    }
    out.push_str("}\n");
    out
}

/// Escapes text for a double-quoted string in the Graphviz language.
fn dot_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}
