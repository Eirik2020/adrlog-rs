//! The ADR directory and every operation that changes it.
//!
//! The directory is `docs/adr` unless the project names another one:
//!
//! ```text
//! docs/adr/
//! ├── 0001-record-architecture-decisions.md    records that stand
//! ├── 0003-use-ethercat.md
//! ├── tags.yaml                                the tags records can use
//! ├── config.yaml                              settings, if any are changed
//! └── superseded/
//!     └── 0002-use-can.md                      records that were replaced
//! ```
//!
//! [`Store`] is the entry point. It finds the directory
//! ([`Store::discover`]), reads the records ([`Store::load`]) and makes the
//! changes behind the commands: [`Store::init`], [`Store::create`],
//! [`Store::set_status`], [`Store::supersede`], [`Store::link`] and
//! [`Store::new_tag`] and [`Store::set_setting`]. [`Store::check`] reports
//! what is inconsistent, what is longer than the [`Settings`] of the
//! project allow, and references in the code to records that were
//! superseded.
//!
//! Rules this module keeps:
//!
//! - An id is never reused. A new record gets the highest id in the
//!   directory plus one, and superseded records count.
//! - A superseded record is history. It moves to `superseded/`, and no
//!   command changes its status again.
//! - Only `adrlog init` creates the directory. Every other command fails when
//!   it is not there, so a mistyped path does not start a second set of
//!   records.
//! - A command works out every file it is going to change before it writes
//!   the first one ([`Changes`]), and refuses a result that no longer parses.
//!   So a record that cannot be changed stops the command while the
//!   directory is still as it was.
//! - Writing several files is still not atomic. If the disk fails halfway,
//!   run the command again: `adrlog supersede` and `adrlog link` finish what is
//!   missing. `adrlog check` reports a half-done superseding, but it cannot see
//!   a link that is missing its link back.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use jiff::civil::Date;
use serde::Deserialize;

use crate::adr::{self, Adr, Status};
use crate::references;
use crate::template::Draft;

/// Where `adrlog init` creates the directory and where `adrlog` looks for it.
pub const DEFAULT_DIR: &str = "docs/adr";
/// File that names the ADR directory of a project, as in adr-tools.
pub const DIR_FILE: &str = ".adr-dir";
/// File in the ADR directory that lists the tags records can use.
pub const TAGS_FILE: &str = "tags.yaml";
/// Subdirectory that holds the superseded records.
pub const SUPERSEDED_DIR: &str = "superseded";
/// File in the ADR directory that holds the settings of the project.
pub const CONFIG_FILE: &str = "config.yaml";

/// The settings of a project, from the config file in the ADR directory.
/// The file is optional, and a setting it does not name keeps its default.
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// The most words the text of a record may have, not counting the front
    /// matter. 0 means that there is no limit.
    pub max_words: usize,
}

impl Default for Settings {
    /// The settings of a project without a config file. The limit is about
    /// two pages of text.
    fn default() -> Settings {
        Settings { max_words: 1000 }
    }
}

/// The settings by name. The names are the keys of the config file, and the
/// comments are what `adrlog config` says about each setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Setting {
    /// The most words the text of a record may have; 0 for no limit
    #[value(name = "max_words")]
    MaxWords,
}

impl Setting {
    /// The name of the setting, as in the config file.
    pub fn name(self) -> String {
        let value = self.to_possible_value().expect("no setting is hidden");
        value.get_name().to_string()
    }

    /// What the setting means, in a few words.
    pub fn meaning(self) -> String {
        let value = self.to_possible_value().expect("no setting is hidden");
        value
            .get_help()
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    /// Checks a new value for the setting and returns it as it is written in
    /// the config file.
    fn parse(self, value: &str) -> Result<String> {
        match self {
            Setting::MaxWords => value
                .trim()
                .parse::<usize>()
                .map(|words| words.to_string())
                .ok()
                .with_context(|| {
                    format!(
                        "`{value}` is not a value for `{}`: give a whole number, or 0 for no limit",
                        self.name()
                    )
                }),
        }
    }
}

impl Settings {
    /// The value of a setting, as it is written in the config file.
    pub fn value(&self, setting: Setting) -> String {
        match setting {
            Setting::MaxWords => self.max_words.to_string(),
        }
    }
}

/// What is known about a new record before it gets an id.
pub struct NewAdr<'a> {
    /// The decision in a few words.
    pub title: &'a str,
    /// The status to start with. Not [`Status::Superseded`].
    pub status: Status,
    /// The day the record is created.
    pub date: Date,
    /// The owner of the session in which the record is made.
    pub owner: &'a str,
    /// Who made the decision: the owner, or [`adr::AGENT`].
    pub decider: &'a str,
    /// Topics of the record. Each one has to be in the tags file.
    pub tags: &'a [String],
    /// Ids of the records that this one replaces. They are retired once the
    /// new record is written.
    pub supersedes: &'a [u32],
    /// Links to existing records, made once the new record is written.
    pub links: &'a [NewLink],
    /// The Markdown below the front matter.
    pub body: &'a str,
}

/// A link from a new record to an existing one, and the link back.
#[derive(Debug, Clone)]
pub struct NewLink {
    /// Id of the existing record.
    pub target: u32,
    /// Name of the link, written to the new record.
    pub link: String,
    /// Name of the link back, written to the existing record.
    pub reverse: String,
}

/// A tag that records can use, as listed in the tags file.
pub struct Tag {
    /// The tag as it is written in records.
    pub name: String,
    /// What the tag is for. May be empty.
    pub description: String,
}

/// An ADR directory on disk. Every operation reads the files again, so a
/// `Store` holds nothing but the path.
pub struct Store {
    /// The directory with the active records.
    dir: PathBuf,
}

impl Store {
    /// Uses `dir` as the ADR directory. It does not have to exist yet.
    pub fn open(dir: impl Into<PathBuf>) -> Store {
        Store { dir: dir.into() }
    }

    /// Finds the ADR directory of the project around the current directory.
    pub fn discover() -> Result<Store> {
        Store::discover_from(&current_dir()?)?.with_context(|| {
            format!(
                "no {DIR_FILE} file or {DEFAULT_DIR} directory here or in any parent directory; run `adrlog init` first"
            )
        })
    }

    /// Finds the ADR directory of the project around `start`, if there is
    /// one. As in adr-tools, the nearest directory at or above `start`
    /// decides: by the path in its `.adr-dir` file, or by having the default
    /// directory.
    pub fn discover_from(start: &Path) -> Result<Option<Store>> {
        Ok(locate(start)?.map(|(root, dir)| Store::open(root.join(dir))))
    }

    /// Prepares the directory for `adrlog init` and returns it, together with
    /// its path as the project knows it, for the text of the first record.
    ///
    /// With `named`, that is the directory, and a `.adr-dir` file in the
    /// current directory remembers it. Without, it is the directory the
    /// other commands would find, or else the default directory below the
    /// current directory. A directory that already has records is refused.
    pub fn init(named: Option<&Path>) -> Result<(Store, PathBuf)> {
        let cwd = current_dir()?;
        let (root, dir) = match named {
            // Tidied, so that `rec/` and `rec` give the same text.
            Some(dir) => (cwd.clone(), dir.components().collect()),
            None => locate(&cwd)?.unwrap_or_else(|| (cwd.clone(), PathBuf::from(DEFAULT_DIR))),
        };
        let store = Store::open(root.join(&dir));
        if store.dir.is_dir() && !store.load()?.is_empty() {
            bail!(
                "{} already contains records; to start other records, name a directory, as in `adrlog init <DIR>`",
                store.dir.strip_prefix(&cwd).unwrap_or(&store.dir).display()
            );
        }
        fs::create_dir_all(&store.dir)
            .with_context(|| format!("cannot create {}", store.dir.display()))?;
        if named.is_some() {
            let dir_file = cwd.join(DIR_FILE);
            fs::write(&dir_file, format!("{}\n", dir.display()))
                .with_context(|| format!("cannot write {}", dir_file.display()))?;
        }
        Ok((store, dir))
    }

    /// The subdirectory for superseded records.
    fn superseded_dir(&self) -> PathBuf {
        self.dir.join(SUPERSEDED_DIR)
    }

    /// Whether the file of the record is in the subdirectory for superseded
    /// records.
    fn in_superseded_dir(&self, adr: &Adr) -> bool {
        adr.path.parent() == Some(self.superseded_dir().as_path())
    }

    /// The path of a record below the ADR directory, with `/` between the parts.
    pub fn rel_path(&self, adr: &Adr) -> String {
        if self.in_superseded_dir(adr) {
            format!("{SUPERSEDED_DIR}/{}", adr.file_name())
        } else {
            adr.file_name()
        }
    }

    /// The path of the tags file.
    fn tags_file(&self) -> PathBuf {
        self.dir.join(TAGS_FILE)
    }

    /// Fails if the directory is not there. Only `adrlog init` creates it.
    fn require_dir(&self) -> Result<()> {
        if !self.dir.is_dir() {
            bail!(
                "there is no ADR directory at {}; check the path, or run `adrlog init` to create it",
                self.dir.display()
            );
        }
        Ok(())
    }

    /// Reads every record. The second value lists the files that could not be
    /// used: unreadable, invalid, or reusing an id.
    pub fn scan(&self) -> Result<(Vec<Adr>, Vec<String>)> {
        self.require_dir()?;
        let mut paths = record_files(&self.dir)?;
        if self.superseded_dir().is_dir() {
            paths.extend(record_files(&self.superseded_dir())?);
        }
        paths.sort();

        let mut adrs: BTreeMap<u32, Adr> = BTreeMap::new();
        let mut problems = Vec::new();
        for path in paths {
            match Adr::read(&path) {
                Err(err) => problems.push(format!("{}: {err:#}", path.display())),
                Ok(adr) => {
                    if let Some(first) = adrs.get(&adr.meta.id) {
                        problems.push(format!(
                            "{}: id {} is already used by {}",
                            path.display(),
                            adr.meta.id,
                            first.path.display()
                        ));
                    } else {
                        adrs.insert(adr.meta.id, adr);
                    }
                }
            }
        }
        Ok((adrs.into_values().collect(), problems))
    }

    /// Reads every record, ordered by id. Fails if any file cannot be used.
    pub fn load(&self) -> Result<Vec<Adr>> {
        let (adrs, problems) = self.scan()?;
        if !problems.is_empty() {
            bail!("{}", problems.join("\n"));
        }
        Ok(adrs)
    }

    /// Reads the record with this id.
    pub fn get(&self, id: u32) -> Result<Adr> {
        find(&self.load()?, id).cloned()
    }

    /// Writes a new record with the next free id, retires the records it
    /// supersedes and links it to the records it names. Returns the path of
    /// the new file.
    pub fn create(&self, new: NewAdr) -> Result<PathBuf> {
        if new.status == Status::Superseded {
            bail!("a new record cannot start out superseded");
        }
        if new.title.trim().is_empty() {
            bail!("the title of a record cannot be empty");
        }
        let adrs = self.load()?;
        let tags = dedup(new.tags);
        let known = self.tags()?;
        for tag in &tags {
            if known.iter().all(|k| k.name != *tag) {
                let lower = tag.to_lowercase();
                match known.iter().find(|k| k.name.to_lowercase() == lower) {
                    Some(k) => bail!("there is no tag `{tag}`; the tag is written `{}`", k.name),
                    None => bail!(
                        "there is no tag `{tag}`; see `adrlog tag list` for the tags, or make it with `adrlog tag new {tag}`"
                    ),
                }
            }
        }
        let supersedes = dedup(new.supersedes);
        let retiring = supersedes
            .iter()
            .map(|&id| active(&adrs, id))
            .collect::<Result<Vec<_>>>()?;

        let draft = Draft {
            // Ids are never reused, so count from the highest one ever given.
            id: adrs
                .iter()
                .map(|adr| adr.meta.id)
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .context("the highest id in use is the largest possible number")?,
            title: new.title,
            status: new.status,
            date: new.date,
            owner: new.owner,
            decider: new.decider,
            tags: &tags,
            supersedes: &supersedes,
            body: new.body,
        };
        let path = self.dir.join(draft.file_name());

        let mut changes = Changes::default();
        changes.create(&path, draft.render());
        for old in retiring {
            self.retire(&mut changes, old, draft.id)?;
        }
        for link in new.links {
            let (name, reverse) = (link_name(&link.link)?, link_name(&link.reverse)?);
            let target = find(&adrs, link.target)?;
            changes.edit(&path, |adr, text| linked(adr, text, &name, target.meta.id))?;
            changes.edit(&target.path, |adr, text| {
                linked(adr, text, &reverse, draft.id)
            })?;
        }
        changes.write()?;
        Ok(path)
    }

    /// Changes the status of a record. Superseding has its own command
    /// because it involves a second record.
    pub fn set_status(&self, id: u32, status: Status) -> Result<()> {
        if status == Status::Superseded {
            bail!("use `adrlog supersede {id} --by <NEW>` to mark a record as superseded");
        }
        let adrs = self.load()?;
        let adr = active(&adrs, id)?;
        let mut changes = Changes::default();
        changes.edit(&adr.path, |_, text| {
            adr::set_field(text, "status", status.as_str())
        })?;
        changes.write()
    }

    /// Marks `old` as superseded by `new`, where both records already exist.
    pub fn supersede(&self, old: u32, new: u32) -> Result<()> {
        if old == new {
            bail!("a record cannot supersede itself");
        }
        let adrs = self.load()?;
        let old = active(&adrs, old)?;
        let new = find(&adrs, new)?;
        if replaced_by(&adrs, new, old.meta.id) {
            bail!(
                "ADR {} was itself replaced by ADR {}, so it cannot supersede it",
                new.meta.id,
                old.meta.id
            );
        }
        let mut changes = Changes::default();
        changes.edit(&new.path, |adr, text| {
            let mut ids = adr.meta.supersedes.clone();
            if ids.contains(&old.meta.id) {
                return Ok(text.to_string());
            }
            ids.push(old.meta.id);
            adr::set_field(text, "supersedes", &adr::ids_value(&ids))
        })?;
        self.retire(&mut changes, old, new.meta.id)?;
        changes.write()
    }

    /// Adds to `changes` what marks a record as superseded by the record
    /// `by`, and its move to the superseded directory.
    fn retire(&self, changes: &mut Changes, old: &Adr, by: u32) -> Result<()> {
        changes.edit(&old.path, |adr, text| {
            let mut by_ids = adr.meta.superseded_by.clone();
            if !by_ids.contains(&by) {
                by_ids.push(by);
            }
            let text = adr::set_field(text, "status", Status::Superseded.as_str())?;
            adr::set_field(&text, "superseded_by", &adr::ids_value(&by_ids))
        })?;
        if !self.in_superseded_dir(old) {
            changes.move_to(&old.path, self.superseded_dir().join(old.file_name()));
        }
        Ok(())
    }

    /// Records a named relation in both records, as `adrlog link` of adr-tools
    /// does: `link` in the source and `reverse` in the target. A link that
    /// is already there is left as it is.
    pub fn link(&self, source: u32, link: &str, target: u32, reverse: &str) -> Result<()> {
        if source == target {
            bail!("a record cannot link to itself");
        }
        let (link, reverse) = (link_name(link)?, link_name(reverse)?);
        let adrs = self.load()?;
        let (source, target) = (find(&adrs, source)?, find(&adrs, target)?);
        let mut changes = Changes::default();
        changes.edit(&source.path, |adr, text| {
            linked(adr, text, &link, target.meta.id)
        })?;
        changes.edit(&target.path, |adr, text| {
            linked(adr, text, &reverse, source.meta.id)
        })?;
        changes.write()
    }

    /// The tags that records can use, ordered by name. The tags file is a
    /// YAML map from the name of a tag to its description, which may be empty.
    pub fn tags(&self) -> Result<Vec<Tag>> {
        let path = self.tags_file();
        if !path.is_file() {
            return Ok(Vec::new());
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        parse_tags(&text).with_context(|| format!("{} is not a map of tags", path.display()))
    }

    /// Adds a tag to the tags file. A tag that already exists is an error,
    /// also when only the case differs, so that one topic keeps one tag.
    pub fn new_tag(&self, name: &str, description: &str) -> Result<()> {
        let name = adr::parse_tag(name).map_err(anyhow::Error::msg)?;
        let lower = name.to_lowercase();
        if let Some(tag) = self
            .tags()?
            .iter()
            .find(|tag| tag.name.to_lowercase() == lower)
        {
            bail!("the tag `{}` already exists", tag.name);
        }
        let description = description.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut line = format!("{}:", adr::yaml_scalar(&name));
        if !description.is_empty() {
            line.push_str(&format!(" {}", adr::yaml_scalar(&description)));
        }

        self.require_dir()?;
        let path = self.tags_file();
        let mut text = read_or_empty(&path)?;
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&line);
        text.push('\n');
        // The line goes at the end, which only works for a map written one
        // tag per line. Check before the file is changed.
        if !parse_tags(&text).is_ok_and(|tags| tags.iter().any(|tag| tag.name == name)) {
            bail!(
                "cannot add a line to {} as it is written; add the tag `{name}` by hand",
                path.display()
            );
        }
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
    }

    /// The settings of the project: the defaults, changed by what the
    /// config file sets.
    pub fn settings(&self) -> Result<Settings> {
        self.require_dir()?;
        let path = self.dir.join(CONFIG_FILE);
        if !path.is_file() {
            return Ok(Settings::default());
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let settings: Option<Settings> = serde_yaml_ng::from_str(&text)
            .with_context(|| format!("{} is not valid", path.display()))?;
        Ok(settings.unwrap_or_default())
    }

    /// Changes one setting in the config file, which is created if the
    /// project has none yet. Only the line of that setting is replaced, so
    /// the other lines of the file stay as they are, comments included.
    pub fn set_setting(&self, setting: Setting, value: &str) -> Result<()> {
        self.require_dir()?;
        // Refuses a config file that is not valid as it is.
        self.settings()?;
        let (name, value) = (setting.name(), setting.parse(value)?);

        let path = self.dir.join(CONFIG_FILE);
        let old = read_or_empty(&path)?;
        let (prefix, line) = (format!("{name}:"), format!("{name}: {value}\n"));
        let mut text = String::new();
        let mut replaced = false;
        for old_line in old.split_inclusive('\n') {
            if !replaced && old_line.starts_with(&prefix) {
                // Follow the line ending of the line that is replaced.
                let eol = if old_line.ends_with("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                text.push_str(line.trim_end());
                text.push_str(eol);
                replaced = true;
            } else {
                text.push_str(old_line);
            }
        }
        if !replaced {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&line);
        }
        // Replacing one line only works for a file written one setting per
        // line. Check before the file is changed.
        let set = serde_yaml_ng::from_str::<Option<Settings>>(&text)
            .is_ok_and(|settings| settings.unwrap_or_default().value(setting) == value);
        if !set {
            bail!(
                "cannot change {} as it is written; set `{name}` by hand",
                path.display()
            );
        }
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Lists everything that is inconsistent in the directory, every record
    /// that is longer than the settings allow, and every reference in the
    /// code and the documentation to a superseded record or one that does
    /// not exist (see [`crate::references`]).
    pub fn check(&self) -> Result<Vec<String>> {
        let (adrs, mut problems) = self.scan()?;
        let tags = self.tags()?;
        let settings = self.settings()?;
        let by_id: BTreeMap<u32, &Adr> = adrs.iter().map(|adr| (adr.meta.id, adr)).collect();

        for adr in &adrs {
            let id = adr.meta.id;
            let mut problem =
                |text: String| problems.push(format!("{}: {text}", adr.path.display()));

            if file_id(&adr.file_name()) != Some(id) {
                problem(format!("the file name does not start with the id {id}"));
            }
            let superseded = adr.meta.status == Status::Superseded;
            match (superseded, self.in_superseded_dir(adr)) {
                (true, false) => problem(format!("superseded, but not in {SUPERSEDED_DIR}/")),
                (false, true) => problem(format!(
                    "in {SUPERSEDED_DIR}/, but the status is {}",
                    adr.meta.status
                )),
                _ => {}
            }
            // A superseded record is history, so the limit does not apply.
            let words = adr.body.split_whitespace().count();
            if !superseded && settings.max_words > 0 && words > settings.max_words {
                problem(format!(
                    "the text is {words} words long, and the limit is {} (`max_words` in {CONFIG_FILE})",
                    settings.max_words
                ));
            }
            if superseded && adr.meta.superseded_by.is_empty() {
                problem("superseded, but `superseded_by` is not set".to_string());
            }
            if !superseded && !adr.meta.superseded_by.is_empty() {
                problem(format!(
                    "`superseded_by` is set, but the status is {}",
                    adr.meta.status
                ));
            }
            for other in &adr.meta.supersedes {
                match by_id.get(other) {
                    None => problem(format!("supersedes ADR {other}, which does not exist")),
                    Some(old) if !old.meta.superseded_by.contains(&id) => problem(format!(
                        "supersedes ADR {other}, which does not list it in `superseded_by`"
                    )),
                    Some(_) => {}
                }
            }
            for other in &adr.meta.superseded_by {
                match by_id.get(other) {
                    None => problem(format!("superseded by ADR {other}, which does not exist")),
                    Some(new) if !new.meta.supersedes.contains(&id) => problem(format!(
                        "superseded by ADR {other}, which does not list it in `supersedes`"
                    )),
                    Some(_) => {}
                }
            }
            for tag in &adr.meta.tags {
                if tags.iter().all(|known| known.name != *tag) {
                    problem(format!("uses the tag `{tag}`, which is not in {TAGS_FILE}"));
                }
            }
            if adr.meta.decider != adr.meta.owner && adr.meta.decider != adr::AGENT {
                problem(format!(
                    "the decider is `{}`, but it must be the owner (`{}`) or `{}`",
                    adr.meta.decider,
                    adr.meta.owner,
                    adr::AGENT
                ));
            }
            for (name, ids) in &adr.meta.links {
                for other in ids.iter().filter(|other| !by_id.contains_key(other)) {
                    problem(format!(
                        "links to ADR {other} ({name}), which does not exist"
                    ));
                }
            }
        }
        problems.extend(references::check(&self.dir, &adrs)?);
        Ok(problems)
    }
}

/// Finds the record with this id in a list of loaded records.
pub fn find(adrs: &[Adr], id: u32) -> Result<&Adr> {
    adrs.iter()
        .find(|adr| adr.meta.id == id)
        .with_context(|| format!("ADR {id} does not exist"))
}

/// Finds a record that can still change: superseded records are history.
fn active(adrs: &[Adr], id: u32) -> Result<&Adr> {
    let adr = find(adrs, id)?;
    if adr.meta.status == Status::Superseded {
        bail!("ADR {id} is already superseded");
    }
    Ok(adr)
}

/// Whether `adr` was replaced by the record `by`, directly or through other
/// records in between.
fn replaced_by(adrs: &[Adr], adr: &Adr, by: u32) -> bool {
    let mut seen = BTreeSet::new();
    let mut later = adr.meta.superseded_by.clone();
    while let Some(id) = later.pop() {
        if id == by {
            return true;
        }
        if seen.insert(id)
            && let Ok(next) = find(adrs, id)
        {
            later.extend(&next.meta.superseded_by);
        }
    }
    false
}

/// Tidies the name of a relation. Superseding is not a plain link: it also
/// changes the status and the place of the old record.
fn link_name(name: &str) -> Result<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = name.to_lowercase();
    if name.is_empty() {
        bail!("the name of a link cannot be empty");
    }
    if lower.starts_with("supersede") || lower.starts_with("supercede") {
        bail!(
            "use `adrlog supersede <OLD> --by <NEW>` or `adrlog new --supersedes <OLD>` to supersede a record"
        );
    }
    Ok(name)
}

/// The text of a record with the record `to` added under the relation `name`
/// in its `links`. The same text if that link is already there.
fn linked(adr: &Adr, text: &str, name: &str, to: u32) -> Result<String> {
    let mut links = adr.meta.links.clone();
    match links.iter_mut().find(|(existing, _)| existing == name) {
        Some((_, ids)) if ids.contains(&to) => return Ok(text.to_string()),
        Some((_, ids)) => ids.push(to),
        None => links.push((name.to_string(), vec![to])),
    }
    adr::set_field(text, "links", &adr::links_value(&links))
}

/// Removes repeated values, keeping the first of each.
fn dedup<T: Clone + Ord>(values: &[T]) -> Vec<T> {
    let mut seen = BTreeSet::new();
    values
        .iter()
        .filter(|value| seen.insert(*value))
        .cloned()
        .collect()
}

/// Reads the text of a tags file: a YAML map from the name of a tag to its
/// description, which may be empty. The tags are ordered by name.
fn parse_tags(text: &str) -> Result<Vec<Tag>> {
    let tags: Option<BTreeMap<String, Option<String>>> = serde_yaml_ng::from_str(text)?;
    Ok(tags
        .unwrap_or_default()
        .into_iter()
        .map(|(name, description)| Tag {
            name,
            description: description.unwrap_or_default(),
        })
        .collect())
}

/// Reads a file that does not have to exist: a missing file reads as empty.
fn read_or_empty(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(err).with_context(|| format!("cannot read {}", path.display())),
    }
}

/// The current directory, from which the directory of the project is found.
fn current_dir() -> Result<PathBuf> {
    env::current_dir().context("cannot read the current directory")
}

/// Finds the project around `start`: the nearest directory at or above it
/// that has a `.adr-dir` file or the default ADR directory. Returns that
/// directory and the path of the ADR directory below it.
fn locate(start: &Path) -> Result<Option<(PathBuf, PathBuf)>> {
    for root in start.ancestors() {
        let dir_file = root.join(DIR_FILE);
        if dir_file.is_file() {
            let text = fs::read_to_string(&dir_file)
                .with_context(|| format!("cannot read {}", dir_file.display()))?;
            // Some editors start a file with a byte order mark.
            let named = text.trim_start_matches('\u{feff}').trim();
            if named.is_empty() || named.contains('\n') {
                bail!(
                    "{} has to hold the path of the ADR directory on one line, and nothing else",
                    dir_file.display()
                );
            }
            return Ok(Some((root.to_path_buf(), PathBuf::from(named))));
        }
        if root.join(DEFAULT_DIR).is_dir() {
            return Ok(Some((root.to_path_buf(), PathBuf::from(DEFAULT_DIR))));
        }
    }
    Ok(None)
}

/// Changes to record files, worked out in full before any file is touched.
///
/// A command adds every change it is going to make and then calls
/// [`Changes::write`]. Each changed text is parsed when it is added, so a
/// record that cannot be changed stops the command before anything is
/// written. Changes to the same file build on each other.
#[derive(Default)]
struct Changes {
    /// The files to write, in the order they were first changed.
    files: Vec<Change>,
}

/// One file that [`Changes`] is going to write.
struct Change {
    /// Where the file is now. `None` for a file that does not exist yet.
    from: Option<PathBuf>,
    /// Where the file is written.
    to: PathBuf,
    /// The full text to write.
    text: String,
}

impl Changes {
    /// Adds a file that does not exist yet.
    fn create(&mut self, path: &Path, text: String) {
        self.files.push(Change {
            from: None,
            to: path.to_path_buf(),
            text,
        });
    }

    /// Changes the text of the record at `path`. `change` gets the record as
    /// it is after the changes made so far, parsed and as text, and returns
    /// the new text.
    fn edit(
        &mut self,
        path: &Path,
        change: impl FnOnce(&Adr, &str) -> Result<String>,
    ) -> Result<()> {
        let known = |file: &Change| file.from.as_deref().unwrap_or(&file.to) == path;
        let at = match self.files.iter().position(known) {
            Some(at) => at,
            None => {
                let text = fs::read_to_string(path)
                    .with_context(|| format!("cannot read {}", path.display()))?;
                self.files.push(Change {
                    from: Some(path.to_path_buf()),
                    to: path.to_path_buf(),
                    text,
                });
                self.files.len() - 1
            }
        };
        let file = &mut self.files[at];
        let adr = Adr::parse(&file.text, path.to_path_buf())
            .with_context(|| format!("cannot read {}", path.display()))?;
        let text = change(&adr, &file.text)?;
        Adr::parse(&text, path.to_path_buf()).with_context(|| {
            format!(
                "cannot change the front matter of {} as it is written; nothing was changed",
                path.display()
            )
        })?;
        file.text = text;
        Ok(())
    }

    /// Makes the record at `path`, which is changed already, move to `to`.
    fn move_to(&mut self, path: &Path, to: PathBuf) {
        if let Some(file) = self
            .files
            .iter_mut()
            .find(|file| file.from.as_deref() == Some(path))
        {
            file.to = to;
        }
    }

    /// Writes the files. A file that moves is moved first and then written,
    /// so that a failure in between leaves a state that running the command
    /// again repairs.
    fn write(self) -> Result<()> {
        for file in self.files {
            let written = match &file.from {
                None => fs::File::create_new(&file.to)
                    .and_then(|mut new| new.write_all(file.text.as_bytes())),
                Some(from) => {
                    move_file(from, &file.to).and_then(|()| fs::write(&file.to, &file.text))
                }
            };
            written.with_context(|| format!("cannot write {}", file.to.display()))?;
        }
        Ok(())
    }
}

/// Moves a file, creating the directory it moves to. Does nothing if the
/// file is already there.
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if from == to {
        return Ok(());
    }
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::rename(from, to)
}

/// The id a record file name starts with: `0003-use-ethercat.md` -> 3.
/// Other Markdown files in the directory, such as a README, are not records.
fn file_id(name: &str) -> Option<u32> {
    let (number, _) = name.strip_suffix(".md")?.split_once('-')?;
    number.parse().ok()
}

/// The record files directly in `dir`.
fn record_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    let entries = fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| format!("cannot read {}", dir.display()))?;
        let is_record = file_id(&entry.file_name().to_string_lossy()).is_some();
        if is_record && entry.file_type()?.is_file() {
            paths.push(entry.path());
        }
    }
    Ok(paths)
}
