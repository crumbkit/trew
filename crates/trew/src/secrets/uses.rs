//! The secret names that a repository's workflows and Dependabot file use,
//! read from their YAML, so a comment never counts.
//!
//! GitHub reads a secret only inside an expression, `${{ ... }}`, or in an
//! `if` key, whose whole value is one. Within one, `secrets.NAME` and
//! `secrets['NAME']` name a secret. Any other mention of the `secrets`
//! context, such as `toJSON(secrets)` or `secrets[format(...)]`, hides
//! which names it reads, as does `secrets: inherit` in a job that calls a
//! reusable workflow. A workflow run only by `workflow_call` receives the
//! names its `on.workflow_call.secrets` declares from its caller, so those
//! count in the caller, which passes them by name.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use crate::standards::text_inside;

/// The most characters of a hiding expression that a line quotes.
const QUOTED_CHARS: usize = 80;

/// What the files use.
#[derive(Debug, Default)]
pub(super) struct Uses {
    /// Each name, in capitals, with each file that reads it.
    pub(super) names: BTreeMap<String, BTreeSet<String>>,
    /// A line for each use that hides which names it reads.
    pub(super) hidden: Vec<String>,
}

/// Returns true when `file`, from the root, is a file whose secrets trew
/// reads: a workflow in `.github/workflows`, or the Dependabot file.
fn is_read(file: &str) -> bool {
    if matches!(file, ".github/dependabot.yml" | ".github/dependabot.yaml") {
        return true;
    }
    file.strip_prefix(".github/workflows/").is_some_and(|name| {
        !name.contains('/')
            && Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "yml" || extension == "yaml")
    })
}

/// Reads what the workflows and the Dependabot file of `tracked`, the files
/// git tracks under `root`, use, or says which file is not YAML that trew
/// reads.
pub(super) fn read(root: &Path, tracked: &BTreeSet<String>) -> Result<Uses, String> {
    let mut uses = Uses::default();
    for file in tracked.iter().filter(|file| is_read(file)) {
        let text = text_inside(root, Path::new(file))?;
        let node =
            parse(&text).map_err(|why| format!("{file} is not YAML that trew reads: {why}"))?;
        uses.add(file, &node);
    }
    Ok(uses)
}

/// Parses `text` as YAML, refusing a key given twice and anchors that
/// expand past serde-saphyr's default budget, as the Dependabot checks do.
pub(super) fn parse(text: &str) -> Result<Node, String> {
    let mut options = serde_saphyr::Options::default();
    options.with_snippet = false;
    serde_saphyr::from_str_with_options::<Option<Node>>(text, options)
        .map(|node| node.unwrap_or(Node::Other))
        .map_err(|error| {
            error
                .to_string()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
}

/// One YAML value, as far as the scan needs it.
#[derive(Debug, PartialEq)]
pub(super) enum Node {
    /// A string.
    Text(String),
    /// Any other scalar.
    Other,
    /// A sequence.
    List(Vec<Node>),
    /// A mapping, in the file's order.
    Map(Vec<(Node, Node)>),
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

/// Builds a [`Node`] from whatever the parser gives.
struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a YAML value")
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_i128<E: de::Error>(self, _: i128) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_u128<E: de::Error>(self, _: u128) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_char<E: de::Error>(self, value: char) -> Result<Node, E> {
        Ok(Node::Text(value.to_string()))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Node, E> {
        Ok(Node::Text(value.to_owned()))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Node, E> {
        Ok(Node::Text(value))
    }

    fn visit_bytes<E: de::Error>(self, _: &[u8]) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_none<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Node, D::Error> {
        Node::deserialize(deserializer)
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(self, deserializer: D) -> Result<Node, D::Error> {
        Node::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Node, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Node::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Node, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(Node::Map(entries))
    }
}

impl Node {
    /// Returns the string, when the node is one.
    fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Other | Self::List(_) | Self::Map(_) => None,
        }
    }

    /// Returns the value of `key`, when the node is a mapping that has it.
    fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Map(entries) => entries
                .iter()
                .find(|(name, _)| name.text() == Some(key))
                .map(|(_, value)| value),
            Self::Text(_) | Self::Other | Self::List(_) => None,
        }
    }
}

/// Returns, in capitals, each name that the workflow `root` receives from
/// its caller: those its `on.workflow_call.secrets` declares, when
/// `workflow_call` is its only trigger.
fn received(root: &Node) -> BTreeSet<String> {
    let Some(Node::Map(triggers)) = root.get("on") else {
        return BTreeSet::new();
    };
    let [(trigger, call)] = triggers.as_slice() else {
        return BTreeSet::new();
    };
    if trigger.text() != Some("workflow_call") {
        return BTreeSet::new();
    }
    match call.get("secrets") {
        Some(Node::Map(declared)) => declared
            .iter()
            .filter_map(|(name, _)| name.text())
            .map(str::to_ascii_uppercase)
            .collect(),
        _ => BTreeSet::new(),
    }
}

/// What one expression says of the `secrets` context.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Reference {
    /// It reads the secret of this name.
    Named(String),
    /// It reads the context in a way that hides which names, quoted.
    Hidden(String),
}

impl Uses {
    /// Adds what `node`, the whole of `file`, uses.
    pub(super) fn add(&mut self, file: &str, node: &Node) {
        let received = received(node);
        let mut path = Vec::new();
        self.walk(file, node, &received, &mut path);
    }

    /// Adds what `node`, at `path` in `file`, uses.
    fn walk(
        &mut self,
        file: &str,
        node: &Node,
        received: &BTreeSet<String>,
        path: &mut Vec<String>,
    ) {
        match node {
            Node::Text(text) => {
                let whole = path.last().is_some_and(|key| key == "if");
                self.scan(file, text, whole, received, path);
            }
            Node::Other => {}
            Node::List(items) => {
                for (number, item) in items.iter().enumerate() {
                    path.push(number.to_string());
                    self.walk(file, item, received, path);
                    path.pop();
                }
            }
            Node::Map(entries) => {
                for (key, value) in entries {
                    let name = key.text().unwrap_or("?").to_owned();
                    if name == "secrets" && value.text() == Some("inherit") {
                        path.push(name.clone());
                        self.hidden.push(format!(
                            "{file} passes every secret to a reusable workflow with `secrets: inherit` at {}; pass each secret by name",
                            path.join(".")
                        ));
                        path.pop();
                    }
                    if let Node::Text(text) = key {
                        self.scan(file, text, false, received, path);
                    }
                    path.push(name);
                    self.walk(file, value, received, path);
                    path.pop();
                }
            }
        }
    }

    /// Adds each reference of `text`, a string at `path` in `file`: of its
    /// expressions, or of the whole of it when `whole`.
    fn scan(
        &mut self,
        file: &str,
        text: &str,
        whole: bool,
        received: &BTreeSet<String>,
        path: &[String],
    ) {
        let expressions = if whole && !text.contains("${{") {
            vec![text]
        } else {
            expressions(text)
        };
        for reference in expressions.into_iter().flat_map(references) {
            match reference {
                Reference::Named(name) => {
                    let name = name.to_ascii_uppercase();
                    if !received.contains(&name) {
                        self.names.entry(name).or_default().insert(file.to_owned());
                    }
                }
                Reference::Hidden(quoted) => self.hidden.push(format!(
                    "{file} reads secrets without naming each one, in `{quoted}` at {}; name each as secrets.NAME",
                    path.join(".")
                )),
            }
        }
    }
}

/// Returns the text inside each `${{ ... }}` of `text`. A `}}` inside a
/// quoted string does not end one, and an unclosed one runs to the end.
pub(super) fn expressions(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((_, inside)) = rest.split_once("${{") {
        let mut quoted = false;
        let mut end = None;
        let mut previous = None;
        for (at, char) in inside.char_indices() {
            match char {
                '\'' => quoted = !quoted,
                '}' if !quoted && previous == Some('}') => {
                    end = Some(at - 1);
                    break;
                }
                _ => {}
            }
            previous = Some(char);
        }
        let Some(end) = end else {
            found.push(inside);
            break;
        };
        found.push(inside.get(..end).unwrap_or(inside));
        rest = inside.get(end + 2..).unwrap_or("");
    }
    found
}

/// Returns true for a character of an identifier in an expression.
const fn is_ident(char: char) -> bool {
    char.is_ascii_alphanumeric() || char == '_' || char == '-'
}

/// The characters of one expression, read from a position that only moves
/// forward.
struct Scan {
    /// The expression's characters.
    chars: Vec<char>,
}

impl Scan {
    /// Returns the character at `at`, if the expression is that long.
    fn at(&self, at: usize) -> Option<char> {
        self.chars.get(at).copied()
    }

    /// Returns the characters from `from` to `to`, as a string.
    fn text(&self, from: usize, to: usize) -> String {
        self.chars
            .get(from..to)
            .unwrap_or_default()
            .iter()
            .collect()
    }

    /// Returns the end of the identifier that starts at `at`.
    fn ident_end(&self, mut at: usize) -> usize {
        while self.at(at).is_some_and(is_ident) {
            at += 1;
        }
        at
    }

    /// Returns the first position at or after `at` that is not whitespace.
    fn skip_space(&self, mut at: usize) -> usize {
        while self.at(at).is_some_and(char::is_whitespace) {
            at += 1;
        }
        at
    }

    /// Returns the last position before `at` that is not whitespace.
    fn back(&self, at: usize) -> Option<usize> {
        self.chars
            .get(..at)
            .unwrap_or_default()
            .iter()
            .rposition(|char| !char.is_whitespace())
    }

    /// Returns the end of the string literal that starts at `start`, after
    /// its closing quote, and its text. `''` is a quote within it.
    fn literal(&self, start: usize) -> (usize, String) {
        let mut text = String::new();
        let mut at = start + 1;
        while let Some(char) = self.at(at) {
            if char == '\'' {
                if self.at(at + 1) == Some('\'') {
                    text.push('\'');
                    at += 2;
                    continue;
                }
                return (at + 1, text);
            }
            text.push(char);
            at += 1;
        }
        (at, text)
    }

    /// Returns what the `secrets` that runs from `start` to `at` reads,
    /// and where the scan goes on.
    fn reference(&self, start: usize, at: usize) -> (Reference, usize) {
        let next = self.skip_space(at);
        match self.at(next) {
            Some('.') => {
                let name_start = self.skip_space(next + 1);
                let end = self.ident_end(name_start);
                if end > name_start {
                    return (Reference::Named(self.text(name_start, end)), end);
                }
            }
            Some('[') => {
                let open = self.skip_space(next + 1);
                if self.at(open) == Some('\'') {
                    let (after, name) = self.literal(open);
                    let close = self.skip_space(after);
                    if self.at(close) == Some(']') {
                        return (Reference::Named(name), close + 1);
                    }
                }
            }
            _ => {}
        }
        (Reference::Hidden(self.quote(start)), at)
    }

    /// Returns the hiding use that starts at `start`: `secrets` with the
    /// properties and indexes that follow it, or the whole call when it is
    /// the argument of one, with its whitespace collapsed and cut to
    /// [`QUOTED_CHARS`] characters.
    fn quote(&self, start: usize) -> String {
        let mut from = start;
        if let Some(open) = self.back(start)
            && self.at(open) == Some('(')
        {
            let mut name = open;
            while name > 0 && self.at(name - 1).is_some_and(is_ident) {
                name -= 1;
            }
            if name < open {
                from = name;
            }
        }
        let mut depth = 0_usize;
        let mut at = from;
        while let Some(char) = self.at(at) {
            match char {
                '\'' if depth > 0 => {
                    at = self.literal(at).0;
                    continue;
                }
                '(' | '[' => depth += 1,
                ')' | ']' if depth == 0 => break,
                ')' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        at += 1;
                        break;
                    }
                }
                char if depth == 0 && !(is_ident(char) || char == '.' || char == '*') => break,
                _ => {}
            }
            at += 1;
        }
        let text = self.text(from, at);
        let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
        collapsed.chars().take(QUOTED_CHARS).collect()
    }
}

/// Returns what `expression` says of the `secrets` context. String
/// literals are skipped, and so is a property named `secrets` of another
/// object, such as `github.event.secrets`.
pub(super) fn references(expression: &str) -> Vec<Reference> {
    let scan = Scan {
        chars: expression.chars().collect(),
    };
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(char) = scan.at(at) {
        if char == '\'' {
            at = scan.literal(at).0;
            continue;
        }
        if !is_ident(char) {
            at += 1;
            continue;
        }
        let start = at;
        at = scan.ident_end(at);
        let property = scan
            .back(start)
            .is_some_and(|before| scan.at(before) == Some('.'));
        if property || !scan.text(start, at).eq_ignore_ascii_case("secrets") {
            continue;
        }
        let (reference, end) = scan.reference(start, at);
        found.push(reference);
        at = end;
    }
    found
}
