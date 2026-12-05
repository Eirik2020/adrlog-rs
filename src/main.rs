//! The `adrlog` command line.
//!
//! This file defines the commands and their options, and [`run`] turns each
//! command into calls to the other modules:
//!
//! - [`adr`]: the format of a record file, and how to read and change one.
//! - [`template`]: the text that a new record starts with.
//! - [`store`]: the ADR directory and every operation that changes it.
//! - [`references`]: references to records in the code and the
//!   documentation, for `adrlog check`.
//! - [`generate`]: the reports of `adrlog generate`.
//! - [`book`]: the mdBook preprocessor behind `adrlog mdbook`.
//!
//! What depends on the person and the moment is read here and passed on, so
//! that the other modules do not look it up themselves: the owner of the
//! session (from git), today's date, and the editor. Finding the ADR
//! directory is left to [`store`].
//!
//! The doc comments on the commands and options below are the help texts
//! that `adrlog --help` prints, so they are written for users of the tool.

mod adr;
mod book;
mod generate;
mod references;
mod store;
mod template;

use std::env;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, IsTerminal, Write as _};
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};

use anyhow::{Context, Result, bail};
use clap::builder::{OsStringValueParser, PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum, ValueHint};
use jiff::civil::Date;
use mdbook_preprocessor::Preprocessor;

use adr::Status;
use store::{NewAdr, NewLink, Setting, Store};

/// The skill that `adrlog skill` prints: instructions for an AI agent on
/// how to write records with this version of `adrlog`. It is the skill that
/// this repository uses itself, so the two cannot differ
/// ([ADR 15](https://eirik2020.github.io/adrlog-rs/adr/0015-print-the-skill-that-the-repository-itself-uses.html)).
const SKILL: &str = include_str!("../.claude/skills/adrlog-record-writing/SKILL.md");

/// Create and maintain architecture decision records.
#[derive(Parser)]
#[command(name = "adrlog", version)]
struct Cli {
    /// ADR directory [default: named by .adr-dir, or docs/adr, at or above the current directory]
    // Parsed as any text, so that an empty $ADR_DIR is not an error: `run`
    // takes it as none.
    #[arg(
        long,
        global = true,
        env = "ADR_DIR",
        value_name = "DIR",
        value_hint = ValueHint::DirPath,
        value_parser = OsStringValueParser::new().map(PathBuf::from)
    )]
    dir: Option<PathBuf>,

    /// The command to run
    #[command(subcommand)]
    command: Command,
}

/// The commands of `adrlog`. The comments on them are their help texts.
#[derive(Subcommand)]
enum Command {
    /// Create the ADR directory and the first record
    Init {
        /// Directory for the records, remembered in a .adr-dir file [default: the one .adr-dir names, or docs/adr]
        #[arg(value_name = "DIR", value_hint = ValueHint::DirPath)]
        directory: Option<PathBuf>,
        /// Date of the record [default: today]
        #[arg(long, env = "ADR_DATE", value_name = "YYYY-MM-DD", value_parser = parse_date)]
        date: Option<Date>,
    },
    /// Create a new record
    New {
        /// Title of the decision
        #[arg(required = true)]
        title: Vec<String>,
        /// Id of a record that this one replaces; can be given more than once
        #[arg(short, long, value_name = "ID")]
        supersedes: Vec<u32>,
        /// Link to an existing record, as in `-l "5:Amends:Amended by"`; can be given more than once
        #[arg(short, long = "link", value_name = "TARGET:LINK:REVERSE-LINK", value_parser = parse_new_link)]
        links: Vec<NewLink>,
        /// Status of the new record
        #[arg(long, default_value_t = Status::Accepted, value_parser = SettableStatus)]
        status: Status,
        /// Date of the record [default: today]
        #[arg(long, env = "ADR_DATE", value_name = "YYYY-MM-DD", value_parser = parse_date)]
        date: Option<Date>,
        /// The decision was made by an agent, not by the owner of the session
        #[arg(long)]
        agent: bool,
        /// Tags for the record, separated by commas; see `adrlog tag list`
        #[arg(short, long, value_delimiter = ',', value_name = "TAGS", value_parser = adr::parse_tag)]
        tags: Vec<String>,
        /// Do not open the new record in $VISUAL or $EDITOR
        #[arg(long)]
        no_edit: bool,
    },
    /// List the records
    List {
        /// Only list records with this status
        #[arg(long, value_enum)]
        status: Option<Status>,
        /// Only list records with this tag
        #[arg(long)]
        tag: Option<String>,
    },
    /// Print a record
    Show {
        /// Id of the record
        id: u32,
    },
    /// Change the status of a record
    Status {
        /// Id of the record
        id: u32,
        /// The new status; to mark a record as superseded, use `adrlog supersede`
        #[arg(value_parser = SettableStatus)]
        status: Status,
    },
    /// Mark a record as superseded by another existing record
    Supersede {
        /// Id of the record that is replaced
        old: u32,
        /// Id of the record that replaces it
        #[arg(long, value_name = "NEW")]
        by: u32,
    },
    /// Link two records, as in `adrlog link 12 Amends 10 "Amended by"`
    Link {
        /// Id of the record that the link starts from
        source: u32,
        /// Name of the link, recorded in the source
        link: String,
        /// Id of the record that the link points to
        target: u32,
        /// Name of the link back, recorded in the target
        reverse_link: String,
    },
    /// Generate a report about the records
    Generate {
        /// The report to print
        #[command(subcommand)]
        report: Report,
    },
    /// List the tags that records can use, or make a new one
    Tag {
        /// What to do with the tags
        #[command(subcommand)]
        command: TagCommand,
    },
    /// Show the settings of the project, or change one
    Config {
        /// What to do with the settings
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Check that the records are valid and not too long
    Check,
    /// Print a script that makes a shell complete `adrlog` commands and options
    Completions {
        /// The shell that the script is for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Print the skill that teaches an AI agent to write records with `adrlog`
    Skill,
    /// Write the manual pages of `adrlog` to a directory
    Man {
        /// Directory for the pages; it is created if it does not exist
        #[arg(value_name = "DIR", value_hint = ValueHint::DirPath)]
        out: PathBuf,
    },
    /// Run as an mdBook preprocessor
    Mdbook {
        /// Without a command: read a book from stdin and print it with the records added
        #[command(subcommand)]
        command: Option<MdbookCommand>,
    },
}

/// The commands of `adrlog tag`.
#[derive(Subcommand)]
enum TagCommand {
    /// List the tags, with the number of records that use each
    List,
    /// Make a new tag; fails if the tag already exists
    New {
        /// Name of the tag: a single word
        name: String,
        /// What the tag is for
        description: Vec<String>,
    },
}

/// The commands of `adrlog config`.
#[derive(Subcommand)]
enum ConfigCommand {
    /// List the settings with their values
    List,
    /// Change a setting, as in `adrlog config set max_words 500`
    Set {
        /// Name of the setting
        #[arg(value_enum)]
        name: Setting,
        /// The new value
        value: String,
    },
}

/// The reports of `adrlog generate`.
#[derive(Subcommand)]
enum Report {
    /// Print a table of contents in Markdown
    Toc {
        /// Markdown file to put before the table of contents
        #[arg(short, long, value_name = "FILE", value_hint = ValueHint::FilePath)]
        intro: Option<PathBuf>,
        /// Markdown file to put after the table of contents
        #[arg(short, long, value_name = "FILE", value_hint = ValueHint::FilePath)]
        outro: Option<PathBuf>,
        /// Text to put before the file name in each link
        #[arg(short = 'p', long, value_name = "PREFIX", default_value = "")]
        link_prefix: String,
    },
    /// Print the records and their links as a Graphviz graph
    Graph {
        /// Text to put before the file name in each link
        #[arg(short = 'p', long, value_name = "PREFIX", default_value = "")]
        link_prefix: String,
        /// Extension of the published pages that the nodes link to
        #[arg(short = 'e', long, value_name = "EXT", default_value = ".html")]
        link_extension: String,
    },
}

/// What mdBook can ask of a preprocessor besides processing a book.
#[derive(Subcommand)]
enum MdbookCommand {
    /// Exit with 0 if the renderer is supported
    Supports {
        /// Name of the renderer, such as `html`
        renderer: String,
    },
}

/// Runs the command, and turns an error into a message and a failing exit
/// code.
fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

/// Runs one command. The exit code is a failure when `adrlog check` finds
/// problems or mdBook asks about a renderer that is not supported. Everything
/// else that goes wrong is an error.
fn run(cli: Cli) -> Result<ExitCode> {
    // An empty `--dir` or $ADR_DIR is the same as none.
    let dir = cli.dir.filter(|dir| !dir.as_os_str().is_empty());
    let store = || match &dir {
        Some(dir) => Ok(Store::open(dir)),
        None => Store::discover(),
    };

    match cli.command {
        Command::Init { directory, date } => {
            let owner = session_owner()?;
            let date = date.unwrap_or_else(today);
            let (store, dir) = Store::init(directory.or(dir.clone()).as_deref())?;
            let path = store.create(NewAdr {
                title: "Record architecture decisions",
                status: Status::Accepted,
                date,
                owner: &owner,
                decider: &owner,
                tags: &[],
                supersedes: &[],
                links: &[],
                body: &template::init_body(&dir.display().to_string()),
            })?;
            print(&format!("{}\n", shown(&path)))?;
        }
        Command::New {
            title,
            supersedes,
            links,
            status,
            date,
            agent,
            tags,
            no_edit,
        } => {
            let store = store()?;
            let title = title
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let owner = session_owner()?;
            let path = store.create(NewAdr {
                title: &title,
                status,
                date: date.unwrap_or_else(today),
                owner: &owner,
                decider: if agent { adr::AGENT } else { &owner },
                tags: &tags,
                supersedes: &supersedes,
                links: &links,
                body: template::RECORD_BODY,
            })?;
            if !no_edit && let Some(editor) = editor() {
                open_in_editor(&editor, &path)?;
            }
            // Printed after editing, as adr-tools does, so that scripts can use it.
            // See ADR 5.
            print(&format!("{}\n", shown(&path)))?;
        }
        Command::List { status, tag } => {
            let adrs = store()?.load()?;
            let mut table = format!("{:>4}  {:<10}  {:<10}  TITLE\n", "ID", "STATUS", "DATE");
            for adr in adrs
                .iter()
                .filter(|adr| status.is_none_or(|s| adr.meta.status == s))
                .filter(|adr| tag.as_ref().is_none_or(|t| adr.meta.tags.contains(t)))
            {
                let meta = &adr.meta;
                let tags = if meta.tags.is_empty() {
                    String::new()
                } else {
                    format!("  [{}]", meta.tags.join(", "))
                };
                let _ = writeln!(
                    table,
                    "{:>4}  {:<10}  {:<10}  {}{tags}",
                    meta.id, meta.status, meta.date, meta.title
                );
            }
            print(&table)?;
        }
        Command::Show { id } => {
            let adr = store()?.get(id)?;
            let text = fs::read_to_string(&adr.path)
                .with_context(|| format!("cannot read {}", adr.path.display()))?;
            print(&text)?;
        }
        Command::Status { id, status } => store()?.set_status(id, status)?,
        Command::Supersede { old, by } => store()?.supersede(old, by)?,
        Command::Link {
            source,
            link,
            target,
            reverse_link,
        } => store()?.link(source, &link, target, &reverse_link)?,
        Command::Generate { report } => {
            let store = store()?;
            let adrs = store.load()?;
            let read = |file: Option<PathBuf>| {
                file.map(|file| {
                    fs::read_to_string(&file)
                        .with_context(|| format!("cannot read {}", file.display()))
                })
                .transpose()
            };
            let text = match report {
                Report::Toc {
                    intro,
                    outro,
                    link_prefix,
                } => {
                    let (intro, outro) = (read(intro)?, read(outro)?);
                    generate::toc(
                        &store,
                        &adrs,
                        intro.as_deref(),
                        outro.as_deref(),
                        &link_prefix,
                    )
                }
                Report::Graph {
                    link_prefix,
                    link_extension,
                } => generate::graph(&adrs, &link_prefix, &link_extension),
            };
            print(&text)?;
        }
        Command::Tag { command } => {
            let store = store()?;
            match command {
                TagCommand::List => {
                    let adrs = store.load()?;
                    let tags = store.tags()?;
                    let width = tags
                        .iter()
                        .map(|tag| tag.name.len())
                        .max()
                        .unwrap_or(0)
                        .max(3);
                    let mut table = format!("{:<width$}  {:>7}  DESCRIPTION\n", "TAG", "RECORDS");
                    for tag in &tags {
                        let records = adrs
                            .iter()
                            .filter(|adr| adr.meta.tags.contains(&tag.name))
                            .count();
                        let line =
                            format!("{:<width$}  {records:>7}  {}", tag.name, tag.description);
                        let _ = writeln!(table, "{}", line.trim_end());
                    }
                    print(&table)?;
                }
                TagCommand::New { name, description } => {
                    store.new_tag(&name, &description.join(" "))?
                }
            }
        }
        Command::Config { command } => {
            let store = store()?;
            match command {
                ConfigCommand::List => {
                    let settings = store.settings()?;
                    let rows: Vec<(String, String, String)> = Setting::value_variants()
                        .iter()
                        .map(|&setting| {
                            (setting.name(), settings.value(setting), setting.meaning())
                        })
                        .collect();
                    let name = rows.iter().map(|row| row.0.len()).max().unwrap_or(0).max(7);
                    let value = rows.iter().map(|row| row.1.len()).max().unwrap_or(0).max(5);
                    let mut table = format!("{:<name$}  {:>value$}  MEANING\n", "SETTING", "VALUE");
                    for (setting, now, meaning) in rows {
                        let _ = writeln!(table, "{setting:<name$}  {now:>value$}  {meaning}");
                    }
                    print(&table)?;
                }
                ConfigCommand::Set { name, value } => store.set_setting(name, &value)?,
            }
        }
        Command::Check => {
            let problems = store()?.check()?;
            for problem in &problems {
                eprintln!("{problem}");
            }
            if !problems.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Completions { shell } => {
            // clap writes the script from the commands and options above, so
            // the script never lags behind them.
            let mut script = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "adrlog", &mut script);
            print(&String::from_utf8_lossy(&script))?;
        }
        Command::Skill => print(SKILL)?,
        Command::Man { out } => {
            fs::create_dir_all(&out)
                .and_then(|()| clap_mangen::generate_to(Cli::command(), &out))
                .with_context(|| format!("cannot write the manual pages to {}", out.display()))?;
        }
        Command::Mdbook { command } => {
            let preprocessor = book::AdrPreprocessor { dir };
            match command {
                Some(MdbookCommand::Supports { renderer }) => {
                    if !preprocessor.supports_renderer(&renderer)? {
                        return Ok(ExitCode::FAILURE);
                    }
                }
                None => {
                    let (ctx, book) = mdbook_preprocessor::parse_input(io::stdin())?;
                    let book = preprocessor.run(&ctx, book)?;
                    serde_json::to_writer(io::stdout(), &book)?;
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// The owner of a new record: the person whose session this is, known by
/// the user name in their git configuration. Always a human, also when an
/// agent runs the command for them.
fn session_owner() -> Result<String> {
    let output = process::Command::new("git")
        .args(["config", "user.name"])
        .output()
        .context("cannot run git to find the owner of the record")?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || name.is_empty() {
        bail!("cannot tell who owns the record: `git config user.name` is not set");
    }
    Ok(name)
}

/// Parses the `-l` option of `adrlog new`, which has the form adr-tools uses.
fn parse_new_link(text: &str) -> Result<NewLink, String> {
    let mut parts = text.splitn(3, ':');
    let (Some(target), Some(link), Some(reverse)) = (parts.next(), parts.next(), parts.next())
    else {
        return Err("expected TARGET:LINK:REVERSE-LINK".to_string());
    };
    Ok(NewLink {
        target: target
            .trim()
            .parse()
            .map_err(|_| format!("`{target}` is not a record id"))?,
        link: link.to_string(),
        reverse: reverse.to_string(),
    })
}

/// Today's date, for a record that is not given one. The date that
/// adr-tools reads from $ADR_DATE is the `--date` option here, which clap
/// also fills from that variable.
fn today() -> Date {
    jiff::ZonedDateTime::now().date()
}

/// Accepts the statuses that a command can set. `superseded` is not one of
/// them, because a record gets it through superseding: the help text and
/// the shell completions leave it out, and giving it anyway is answered with
/// what to do instead.
#[derive(Clone)]
struct SettableStatus;

impl TypedValueParser for SettableStatus {
    type Value = Status;

    fn parse_ref(
        &self,
        cmd: &clap::Command,
        arg: Option<&clap::Arg>,
        value: &OsStr,
    ) -> Result<Status, clap::Error> {
        if value == Status::Superseded.as_str() {
            let hint = "a record becomes superseded through `adrlog supersede` or `adrlog new --supersedes`\n";
            return Err(clap::Error::raw(ErrorKind::InvalidValue, hint).with_cmd(cmd));
        }
        let statuses = self.possible_values().into_iter().flatten();
        let name = PossibleValuesParser::new(statuses).parse_ref(cmd, arg, value)?;
        Ok(Status::from_str(&name, false).expect("clap accepted the name"))
    }

    fn possible_values(&self) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        let statuses = Status::value_variants()
            .iter()
            .filter(|status| **status != Status::Superseded)
            .filter_map(Status::to_possible_value);
        Some(Box::new(statuses))
    }
}

/// Parses the `--date` option: a date written as `2026-12-04`. An empty
/// value means today, so that an empty $ADR_DATE is the same as none.
fn parse_date(text: &str) -> Result<Date, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(today());
    }
    // The date parser itself accepts more, such as `20261204`.
    let shaped = text.len() == 10
        && text.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return Err("expected a date like 2026-12-04".to_string());
    }
    text.parse().map_err(|err: jiff::Error| err.to_string())
}

/// Prints to stdout. A reader that stops early, as `head` does, is not an
/// error.
fn print(text: &str) -> Result<()> {
    match io::stdout().lock().write_all(text.as_bytes()) {
        Err(err) if err.kind() != io::ErrorKind::BrokenPipe => {
            Err(err).context("cannot write to stdout")
        }
        _ => Ok(()),
    }
}

/// A path as the user would type it: relative to the current directory when possible.
fn shown(path: &Path) -> String {
    let relative = env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(cwd).ok().map(Path::to_path_buf));
    relative.as_deref().unwrap_or(path).display().to_string()
}

/// The editor for a new record, as in adr-tools: $VISUAL, then $EDITOR.
/// Only when the command reads from a terminal, so that a CI job or a script
/// that runs without one does not wait for an editor
/// ([ADR 5](https://eirik2020.github.io/adrlog-rs/adr/0005-follow-the-conventions-of-adr-tools.html)).
fn editor() -> Option<String> {
    if !io::stdin().is_terminal() {
        return None;
    }
    ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .find(|editor| !editor.trim().is_empty())
}

/// Opens the record in the editor and waits until the editor closes.
fn open_in_editor(editor: &str, path: &Path) -> Result<()> {
    // The variable may hold arguments too, as in `code --wait`.
    let mut words = editor.split_whitespace();
    let program = words.next().unwrap_or_default();
    let status = process::Command::new(program)
        .args(words)
        .arg(path)
        .status()
        .with_context(|| {
            format!(
                "created {}, but cannot run the editor `{program}`",
                shown(path)
            )
        })?;
    if !status.success() {
        bail!(
            "created {}, but the editor `{program}` exited with {status}",
            shown(path)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_is_defined_without_mistakes() {
        // clap checks the definitions for mistakes such as two options with
        // the same name, which would otherwise only show when `adrlog` runs.
        Cli::command().debug_assert();
    }
}
