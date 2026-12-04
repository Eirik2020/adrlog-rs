//! The mdBook preprocessor behind `adrlog mdbook`.
//!
//! mdBook runs a preprocessor as a command: it writes the whole book to the
//! command as JSON and reads the changed book back. [`AdrPreprocessor`] adds
//! the records to that book. The book therefore always shows the records as
//! they are on disk, and no generated page has to be committed.
//!
//! The records go into the chapter that has [`MARKER`] on a line of its own:
//!
//! - The marker becomes a table of the records that stand.
//! - Each of those records becomes a sub-chapter.
//! - Superseded records go below one more sub-chapter, "Superseded", which
//!   has a table of its own. They stay out of the main list that way.
//!
//! The pages exist only in the book that is sent back: a record has no
//! Markdown file under the `src` of the book. The page of a record keeps its
//! address when the record is superseded, so links to it keep working.

use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use mdbook_preprocessor::book::{Book, BookItem, Chapter, SectionNumber};
use mdbook_preprocessor::{Preprocessor, PreprocessorContext};
use pulldown_cmark::{Event, Parser};

use crate::adr::{Adr, Status, escape_markdown};
use crate::store::{self, Store};

/// The line in a chapter that marks where the records go.
pub const MARKER: &str = "<!-- adr -->";

/// The preprocessor that `adrlog mdbook` runs.
pub struct AdrPreprocessor {
    /// The ADR directory given with `--dir` or `ADR_DIR`, if any.
    pub dir: Option<PathBuf>,
}

impl Preprocessor for AdrPreprocessor {
    fn name(&self) -> &str {
        "adrlog"
    }

    fn run(&self, ctx: &PreprocessorContext, mut book: Book) -> Result<Book> {
        let adrs = self.store(ctx)?.load()?;
        let mut filled = false;
        let mut also_marked = Vec::new();
        book.for_each_chapter_mut(|chapter| {
            // The pages this preprocessor adds have no source file. They are
            // not searched, so a record can show the marker in its text.
            if chapter.source_path.is_none() {
                return;
            }
            if let Some(marker) = marker_line(&chapter.content) {
                if filled {
                    also_marked.push(chapter.name.clone());
                } else {
                    fill(chapter, marker, &adrs);
                    filled = true;
                }
            }
        });
        if !filled {
            eprintln!(
                "warning: adrlog: no chapter contains `{MARKER}`, so the records are not in the book"
            );
        }
        for name in also_marked {
            eprintln!(
                "warning: adrlog: the chapter `{name}` contains `{MARKER}` too; only the first chapter with it gets the records"
            );
        }
        Ok(book)
    }
}

impl AdrPreprocessor {
    /// The ADR directory for the book: the one given on the command line,
    /// else `dir` in `[preprocessor.adrlog]`, relative to the book root, else
    /// the one the other commands would find from the book root.
    fn store(&self, ctx: &PreprocessorContext) -> Result<Store> {
        if let Some(dir) = &self.dir {
            return Ok(Store::open(dir));
        }
        if let Some(dir) = ctx.config.get::<PathBuf>("preprocessor.adrlog.dir")? {
            return Ok(Store::open(ctx.root.join(dir)));
        }
        Store::discover_from(&ctx.root)?.with_context(|| {
            format!(
                "no {} file or {} directory in {} or in any parent directory; set `dir` in [preprocessor.adrlog]",
                store::DIR_FILE,
                store::DEFAULT_DIR,
                ctx.root.display()
            )
        })
    }
}

/// Finds the line that holds only the marker. A marker in running text, in
/// a code block, or indented as far as a code block does not count, so that
/// a chapter can show the marker as an example without being filled.
fn marker_line(content: &str) -> Option<Range<usize>> {
    Parser::new(content)
        .into_offset_iter()
        .find_map(|(event, at)| {
            // To the Markdown parser, a comment on a line of its own is a
            // block of HTML. A comment in running text is inline HTML, and
            // one in a code block is code.
            let Event::Html(_) = event else {
                return None;
            };
            let start = content[..at.start].rfind('\n').map_or(0, |end| end + 1);
            let end = content[at.start..]
                .find('\n')
                .map_or(content.len(), |end| at.start + end + 1);
            // Not `> <!-- adr -->` or `- <!-- adr -->`: the line holds nothing else.
            (content[start..end].trim() == MARKER).then_some(start..end)
        })
}

/// Name of the sub-chapter that holds the superseded records.
const SUPERSEDED: &str = "Superseded";
/// File name of the page of that sub-chapter.
const SUPERSEDED_PAGE: &str = "superseded.md";

/// Puts the records into `chapter`: an index table where the marker was, a
/// sub-chapter for every record that stands, and a "Superseded" sub-chapter
/// with the records that were replaced.
fn fill(chapter: &mut Chapter, marker: Range<usize>, adrs: &[Adr]) {
    // The generated pages go in a directory of their own, next to the chapter.
    // A record keeps its page when it is superseded: only its place in the
    // table of contents changes.
    let pages_dir = chapter
        .path
        .as_deref()
        .and_then(Path::parent)
        .unwrap_or(Path::new(""))
        .join("adr");
    let record_page = |parent: &Chapter, index: usize, adr: &Adr| {
        let name = format!("ADR {}: {}", adr.meta.id, adr.meta.title);
        let path = pages_dir.join(adr.file_name());
        sub_page(parent, index, &name, page_content(adr, adrs), path)
    };
    let (superseded, standing): (Vec<&Adr>, Vec<&Adr>) = adrs
        .iter()
        .partition(|adr| adr.meta.status == Status::Superseded);

    // The chapter may have numbered sub-chapters of its own. The generated
    // ones are numbered on from them.
    let first = chapter
        .sub_items
        .iter()
        .filter(|item| matches!(item, BookItem::Chapter(page) if page.number.is_some()))
        .count();
    let mut pages: Vec<Chapter> = standing
        .iter()
        .enumerate()
        .map(|(index, adr)| record_page(chapter, first + index, adr))
        .collect();
    let mut index = index_table(&standing, adrs, "adr/");

    if !superseded.is_empty() {
        let content = format!(
            "# {SUPERSEDED}\n\nLater decisions have replaced these records. They are kept as history.\n\n{}",
            index_table(&superseded, adrs, "")
        );
        let path = pages_dir.join(SUPERSEDED_PAGE);
        let mut page = sub_page(chapter, first + pages.len(), SUPERSEDED, content, path);
        page.sub_items = superseded
            .iter()
            .enumerate()
            .map(|(index, adr)| BookItem::Chapter(record_page(&page, index, adr)))
            .collect();
        pages.push(page);

        let records = match superseded.len() {
            1 => "1 superseded record is".to_string(),
            count => format!("{count} superseded records are"),
        };
        index.push_str(&format!(
            "\n{records} listed under [{SUPERSEDED}](adr/{SUPERSEDED_PAGE}).\n"
        ));
    }

    chapter
        .sub_items
        .extend(pages.into_iter().map(BookItem::Chapter));
    // The table needs an empty line on both sides, or the text next to the
    // marker would become part of it.
    let (before, after) = (
        &chapter.content[..marker.start],
        &chapter.content[marker.end..],
    );
    if !before.is_empty() && !before.ends_with("\n\n") {
        index.insert(0, '\n');
    }
    if !after.is_empty() && !after.starts_with(['\n', '\r']) {
        index.push('\n');
    }
    chapter.content.replace_range(marker, &index);
}

/// A generated page below `parent`, as its sub-chapter number `index + 1`.
fn sub_page(parent: &Chapter, index: usize, name: &str, content: String, path: PathBuf) -> Chapter {
    let mut parent_names = parent.parent_names.clone();
    parent_names.push(parent.name.clone());
    let mut page = Chapter::new(name, content, path, parent_names);
    // There is no file under `src` to point to.
    page.source_path = None;
    page.number = parent.number.as_ref().map(|number| {
        let mut number = number.to_vec();
        number.push(index as u32 + 1);
        SectionNumber::new(number)
    });
    page
}

/// A table of `records` with links to their pages, which are in `dir`.
fn index_table(records: &[&Adr], adrs: &[Adr], dir: &str) -> String {
    if records.is_empty() {
        return "No decisions have been recorded yet.\n".to_string();
    }
    // The column for tags is only there when a record has any.
    let tagged = records.iter().any(|adr| !adr.meta.tags.is_empty());
    let mut table = String::from(if tagged {
        "| ADR | Title | Status | Date | Tags |\n|---:|---|---|---|---|\n"
    } else {
        "| ADR | Title | Status | Date |\n|---:|---|---|---|\n"
    });
    for adr in records {
        let mut status = adr.meta.status.to_string();
        if !adr.meta.superseded_by.is_empty() {
            status.push_str(&format!(
                " by {}",
                links(&adr.meta.superseded_by, adrs, dir, false)
            ));
        }
        table.push_str(&format!(
            "| {} | [{}]({dir}{}) | {} | {} |",
            adr.meta.id,
            escape_markdown(&adr.meta.title),
            adr.file_name(),
            status,
            adr.meta.date,
        ));
        if tagged {
            table.push_str(&format!(" {} |", tags(adr)));
        }
        table.push('\n');
    }
    table
}

/// The page of one record: the front matter as a heading and a short list,
/// then the body as written.
fn page_content(adr: &Adr, adrs: &[Adr]) -> String {
    let meta = &adr.meta;
    let mut page = format!("# ADR {}: {}\n\n", meta.id, escape_markdown(&meta.title));
    page.push_str(&format!("- **Status:** {}\n", meta.status));
    page.push_str(&format!("- **Date:** {}\n", meta.date));
    page.push_str(&format!("- **Owner:** {}\n", escape_markdown(&meta.owner)));
    page.push_str(&format!(
        "- **Decider:** {}\n",
        escape_markdown(&meta.decider)
    ));
    if !meta.tags.is_empty() {
        page.push_str(&format!("- **Tags:** {}\n", tags(adr)));
    }
    if !meta.supersedes.is_empty() {
        page.push_str(&format!(
            "- **Supersedes:** {}\n",
            links(&meta.supersedes, adrs, "", true)
        ));
    }
    if !meta.superseded_by.is_empty() {
        page.push_str(&format!(
            "- **Superseded by:** {}\n",
            links(&meta.superseded_by, adrs, "", true)
        ));
    }
    for (name, ids) in &meta.links {
        page.push_str(&format!(
            "- **{}:** {}\n",
            escape_markdown(name),
            links(ids, adrs, "", true)
        ));
    }
    page.push('\n');
    page.push_str(adr.body.trim_start());
    page
}

/// The tags of a record as Markdown text.
fn tags(adr: &Adr) -> String {
    let tags: Vec<String> = adr
        .meta
        .tags
        .iter()
        .map(|tag| escape_markdown(tag))
        .collect();
    tags.join(", ")
}

/// Links to other records, falling back to plain text for an id that has no record.
fn links(ids: &[u32], adrs: &[Adr], dir: &str, with_title: bool) -> String {
    let links: Vec<String> = ids
        .iter()
        .map(|&id| match store::find(adrs, id) {
            Ok(adr) if with_title => {
                format!(
                    "[ADR {id}: {}]({dir}{})",
                    escape_markdown(&adr.meta.title),
                    adr.file_name()
                )
            }
            Ok(adr) => format!("[ADR {id}]({dir}{})", adr.file_name()),
            Err(_) => format!("ADR {id}"),
        })
        .collect();
    links.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn record(id: u32, title: &str, status: &str, extra: &str) -> String {
        format!(
            "---\nid: {id}\ntitle: {title}\nstatus: {status}\ndate: 2026-12-04\nowner: Ada\ndecider: Agent\n{extra}---\n\n## Context\n\nBody of {id}.\n"
        )
    }

    #[test]
    fn fills_the_marked_chapter() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("docs/adr");
        fs::create_dir_all(dir.join("superseded")).unwrap();
        fs::write(
            dir.join("superseded/0001-use-can.md"),
            record(
                1,
                "Use CAN",
                "superseded",
                "tags: [bus]\nsuperseded_by: 2\n",
            ),
        )
        .unwrap();
        fs::write(
            dir.join("0002-use-ethercat.md"),
            record(
                2,
                "Use EtherCAT",
                "accepted",
                "supersedes: 1\nlinks:\n  Relates to: 1\n",
            ),
        )
        .unwrap();

        let mut chapter = Chapter::new(
            "Decisions",
            format!("# Decisions\n\n{MARKER}\n"),
            "decisions.md",
            Vec::new(),
        );
        chapter.number = Some(SectionNumber::new([2]));
        // A sub-chapter that the book already has keeps its number.
        let mut own = Chapter::new("How we decide", String::new(), "how.md", Vec::new());
        own.number = Some(SectionNumber::new([2, 1]));
        chapter.sub_items.push(BookItem::Chapter(own));
        // A chapter that only shows the marker as an example is left alone.
        let intro =
            format!("# Intro\n\nPut `{MARKER}` in a chapter:\n\n```markdown\n{MARKER}\n```\n");
        let mut book = Book::new();
        book.push_item(Chapter::new("Intro", intro.clone(), "intro.md", Vec::new()));
        book.push_item(chapter);

        let ctx = PreprocessorContext::new(
            root.path().to_path_buf(),
            Default::default(),
            "html".to_string(),
        );
        let book = AdrPreprocessor { dir: None }.run(&ctx, book).unwrap();

        let BookItem::Chapter(first) = &book.items[0] else {
            panic!("expected a chapter");
        };
        assert_eq!(first.content, intro);
        assert!(first.sub_items.is_empty());
        let BookItem::Chapter(chapter) = &book.items[1] else {
            panic!("expected a chapter");
        };
        // The chapter lists only the record that stands, and points to the rest.
        assert_eq!(
            chapter.content,
            "# Decisions\n\n\
             | ADR | Title | Status | Date |\n|---:|---|---|---|\n\
             | 2 | [Use EtherCAT](adr/0002-use-ethercat.md) | accepted | 2026-12-04 |\n\n\
             1 superseded record is listed under [Superseded](adr/superseded.md).\n"
        );

        let pages = sub_chapters(chapter);
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[0].name, "How we decide");
        let pages = &pages[1..];
        assert_eq!(pages[0].name, "ADR 2: Use EtherCAT");
        assert_eq!(pages[0].number, Some(SectionNumber::new([2, 2])));
        assert_eq!(pages[0].parent_names, ["Decisions"]);
        assert_eq!(pages[0].source_path, None);
        assert!(pages[0].sub_items.is_empty());
        assert!(pages[0].content.starts_with(
            "# ADR 2: Use EtherCAT\n\n- **Status:** accepted\n- **Date:** 2026-12-04\n- **Owner:** Ada\n- **Decider:** Agent\n- **Supersedes:** [ADR 1: Use CAN](0001-use-can.md)\n- **Relates to:** [ADR 1: Use CAN](0001-use-can.md)\n\n## Context\n"
        ));

        // The superseded record is below a sub-chapter of its own.
        let superseded = pages[1];
        assert_eq!(superseded.name, "Superseded");
        assert_eq!(superseded.number, Some(SectionNumber::new([2, 3])));
        assert_eq!(
            superseded.path.as_deref(),
            Some(Path::new("adr/superseded.md"))
        );
        assert!(superseded.content.starts_with("# Superseded\n\n"));
        assert!(superseded.content.ends_with(
            "| ADR | Title | Status | Date | Tags |\n|---:|---|---|---|---|\n\
             | 1 | [Use CAN](0001-use-can.md) | superseded by [ADR 2](0002-use-ethercat.md) | 2026-12-04 | bus |\n"
        ));

        let old = sub_chapters(superseded);
        assert_eq!(old.len(), 1);
        assert_eq!(old[0].name, "ADR 1: Use CAN");
        assert_eq!(old[0].number, Some(SectionNumber::new([2, 3, 1])));
        assert_eq!(old[0].parent_names, ["Decisions", "Superseded"]);
        // The page of a record stays where it was before it was superseded.
        assert_eq!(
            old[0].path.as_deref(),
            Some(Path::new("adr/0001-use-can.md"))
        );
        assert!(
            old[0]
                .content
                .contains("- **Superseded by:** [ADR 2: Use EtherCAT](0002-use-ethercat.md)")
        );
    }

    #[test]
    fn the_marker_counts_only_on_a_line_of_its_own_outside_code() {
        let found = |content: &str| marker_line(content).map(|line| content[line].to_string());
        assert_eq!(
            found("# A\n\n<!-- adr -->\n"),
            Some("<!-- adr -->\n".into())
        );
        assert_eq!(found("  <!-- adr -->  "), Some("  <!-- adr -->  ".into()));
        assert_eq!(found("Put `<!-- adr -->` in a chapter.\n"), None);
        assert_eq!(found("```\n<!-- adr -->\n```\n"), None);
        assert_eq!(found("    <!-- adr -->\n"), None);
        // Only a fence of the same kind, at least as long, closes a block.
        assert_eq!(found("````\n```\n<!-- adr -->\n```\n````\n"), None);
        assert_eq!(found("```\n~~~\n<!-- adr -->\n```\n"), None);
        // Inline code at the start of a line does not open a block.
        assert_eq!(found("```x``` is code\n\n```\n<!-- adr -->\n```\n"), None);
        assert_eq!(
            found("```\ncode\n```\n<!-- adr -->\n"),
            Some("<!-- adr -->\n".into())
        );
    }

    #[test]
    fn text_next_to_the_marker_stays_out_of_the_table() {
        let mut chapter = Chapter::new(
            "Decisions",
            format!("Before.\n{MARKER}\nAfter.\n"),
            "decisions.md",
            Vec::new(),
        );
        let marker = marker_line(&chapter.content).unwrap();
        fill(&mut chapter, marker, &[]);
        assert_eq!(
            chapter.content,
            "Before.\n\nNo decisions have been recorded yet.\n\nAfter.\n"
        );
    }

    fn sub_chapters(chapter: &Chapter) -> Vec<&Chapter> {
        chapter
            .sub_items
            .iter()
            .map(|item| match item {
                BookItem::Chapter(page) => page,
                _ => panic!("expected a chapter"),
            })
            .collect()
    }
}
