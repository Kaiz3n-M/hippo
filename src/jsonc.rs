//! Changing one entry of a JSON file that people write by hand (JSON with
//! comments and trailing commas, as OpenCode, Zed and others read it): only
//! the text of that entry is touched, so every other byte stays. A new entry
//! goes first in its object, where it needs no change to the line before it,
//! and taking it out again gives back the file as it was.

use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::ops::Range;

struct Member {
    key: String,
    start: usize,
    value: Node,
}

struct Node {
    span: Range<usize>,
    /// The members of an object, or the items of a list, named "0", "1"...
    members: Option<Vec<Member>>,
    list: bool,
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn eat(&mut self, c: u8) -> bool {
        let found = self.next() == Some(c);
        self.at += usize::from(found);
        found
    }

    fn skip(&mut self) {
        self.at = skip(self.text, self.at);
    }

    fn string(&mut self) -> Result<String> {
        let start = self.at;
        if !self.eat(b'"') {
            bail!("expected a string at byte {start}");
        }
        while let Some(c) = self.next() {
            self.at += if c == b'\\' { 2 } else { 1 };
            if c == b'"' {
                return Ok(serde_json::from_str(&self.text[start..self.at])?);
            }
        }
        bail!("a string that does not end")
    }

    fn value(&mut self, depth: usize) -> Result<(Node, Value)> {
        let start = self.at;
        if depth > 100 {
            bail!("nested too deeply");
        }
        let (mut inner, mut is_list) = (None, false);
        let value = match self.next() {
            Some(open @ (b'{' | b'[')) => {
                self.at += 1;
                let close = if open == b'{' { b'}' } else { b']' };
                let (mut members, mut map, mut list) = (Vec::new(), serde_json::Map::new(), Vec::new());
                loop {
                    self.skip();
                    if self.eat(close) {
                        break;
                    }
                    if open == b'{' {
                        let at = self.at;
                        let key = self.string()?;
                        self.skip();
                        if !self.eat(b':') {
                            bail!("expected `:` at byte {}", self.at);
                        }
                        self.skip();
                        let (node, v) = self.value(depth + 1)?;
                        map.insert(key.clone(), v);
                        members.push(Member { key, start: at, value: node });
                    } else {
                        let at = self.at;
                        let (node, v) = self.value(depth + 1)?;
                        members.push(Member { key: list.len().to_string(), start: at, value: node });
                        list.push(v);
                    }
                    self.skip();
                    if !self.eat(b',') && self.next() != Some(close) {
                        bail!("expected `,` at byte {}", self.at);
                    }
                }
                (inner, is_list) = (Some(members), open == b'[');
                if is_list { Value::Array(list) } else { Value::Object(map) }
            }
            Some(b'"') => Value::String(self.string()?),
            _ => {
                while self.next().is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c)) {
                    self.at += 1;
                }
                serde_json::from_str(&self.text[start..self.at]).context("not JSON")?
            }
        };
        Ok((Node { span: start..self.at, members: inner, list: is_list }, value))
    }
}

/// The first byte from `at` that is neither space nor part of a comment.
fn skip(text: &str, mut at: usize) -> usize {
    loop {
        let rest = &text[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("/*") {
            at += rest.find("*/").map_or(rest.len(), |i| i + 2);
        } else if let Some(c) = rest.chars().next().filter(|c| c.is_whitespace() || *c == '\u{feff}') {
            at += c.len_utf8();
        } else {
            return at;
        }
    }
}

fn parse_nodes(text: &str) -> Result<(Node, Value)> {
    let mut p = Parser { text, at: 0 };
    p.skip();
    let out = p.value(0)?;
    p.skip();
    if p.at < text.len() {
        bail!("more after the value, at byte {}", p.at);
    }
    Ok(out)
}

/// The value the file holds; an empty object for a file with nothing in it.
pub fn parse(text: &str) -> Result<Value> {
    if skip(text, 0) == text.len() {
        return Ok(Value::Object(Default::default()));
    }
    Ok(parse_nodes(text)?.1)
}

fn member<'a>(node: &'a Node, key: &str) -> Option<&'a Member> {
    // The last one of a name is the one that counts.
    node.members.as_ref()?.iter().rev().find(|m| m.key == key)
}

/// `value` as it is written where lines start with `indent`.
fn written(value: &Value, indent: &str, unit: &str, newline: &str) -> String {
    let flat = |v: &Value| !v.is_object() && !v.is_array();
    match value {
        Value::Object(m) if !m.is_empty() => {
            let inner = format!("{indent}{unit}");
            let lines: Vec<String> = m
                .iter()
                .map(|(k, v)| {
                    format!("{inner}{}: {}", Value::from(k.as_str()), written(v, &inner, unit, newline))
                })
                .collect();
            format!("{{{newline}{}{newline}{indent}}}", lines.join(&format!(",{newline}")))
        }
        // `["serve"]` stays on one line.
        Value::Array(a) if a.iter().all(flat) => {
            format!("[{}]", a.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))
        }
        Value::Array(a) => {
            let inner = format!("{indent}{unit}");
            let lines: Vec<String> =
                a.iter().map(|v| format!("{inner}{}", written(v, &inner, unit, newline))).collect();
            format!("[{newline}{}{newline}{indent}]", lines.join(&format!(",{newline}")))
        }
        _ => value.to_string(),
    }
}

/// The spaces or tabs the line of byte `at` starts with.
fn indent_of(text: &str, at: usize) -> &str {
    let line = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let rest = &text[line..at];
    &rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()]
}

/// The line ends and the step of indentation `text` uses.
fn style(text: &str) -> (&'static str, &str) {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let unit = text
        .lines()
        .map(|l| &l[..l.len() - l.trim_start_matches([' ', '\t']).len()])
        .find(|i| !i.is_empty())
        .unwrap_or("  ");
    (newline, unit)
}

/// `text` with `item` put first in `node`, an object (under `key`) or a list.
/// Among lines it gets a line of its own; in `{"a": 1}` or `{}` it goes in place.
fn put_first(text: &str, node: &Node, key: Option<&str>, item: &Value) -> String {
    let (newline, unit) = style(text);
    let members = node.members.as_deref().unwrap_or_default();
    let open = node.span.start + 1;
    let name = key.map(|k| format!("{}: ", Value::from(k))).unwrap_or_default();
    let entry = match members.first() {
        Some(first) if text[open..first.start].contains('\n') => {
            let ind = indent_of(text, first.start);
            format!("{newline}{ind}{name}{},", written(item, ind, unit, newline))
        }
        // An object made on the way is written over several lines, so that
        // what is in it stands alone: that tells `remove` it was made here.
        first => {
            let sep = if first.is_some() { ", " } else { "" };
            format!("{name}{}{sep}", written(item, indent_of(text, open), unit, newline))
        }
    };
    let mut out = text.to_string();
    out.insert_str(open, &entry);
    out
}

fn find<'a>(root: &'a Node, path: &[&str]) -> Option<&'a Node> {
    path.iter().try_fold(root, |n, k| member(n, k).map(|m| &m.value))
}

/// `text` with `item` first in the list at `path`, which is made if need be.
pub fn prepend(text: &str, path: &[&str], item: &Value) -> Result<String> {
    if skip(text, 0) < text.len() {
        let (root, _) = parse_nodes(text)?;
        if let Some(node) = find(&root, path) {
            if !node.list {
                bail!("`{}` is not a list", path.join("."));
            }
            return Ok(put_first(text, node, None, item));
        }
    }
    set(text, path, &Value::Array(vec![item.clone()]))
}

/// `text` with the member at `path` holding `value`. Objects on the way are
/// made; one that is something else than an object is left alone (an error).
pub fn set(text: &str, path: &[&str], value: &Value) -> Result<String> {
    let (newline, unit) = style(text);
    let nested = |keys: &[&str]| {
        keys.iter()
            .rev()
            .fold(value.clone(), |v, k| Value::Object([(k.to_string(), v)].into_iter().collect()))
    };
    if skip(text, 0) == text.len() {
        let all = written(&nested(path), "", unit, newline);
        let gap = if text.is_empty() || text.ends_with('\n') { "" } else { newline };
        return Ok(format!("{text}{gap}{all}{newline}"));
    }
    let (root, _) = parse_nodes(text)?;
    let mut node = &root;
    for (i, key) in path.iter().enumerate() {
        if node.members.is_none() || node.list {
            bail!("`{}` is not an object", path[..i].join("."));
        }
        if let Some(m) = member(node, key) {
            if i + 1 < path.len() {
                node = &m.value;
                continue;
            }
            if parse(&text[m.value.span.clone()]).is_ok_and(|v| v == *value) {
                return Ok(text.to_string());
            }
            let new = written(value, indent_of(text, m.start), unit, newline);
            let mut out = text.to_string();
            out.replace_range(m.value.span.clone(), &new);
            return Ok(out);
        }
        return Ok(put_first(text, node, Some(key), &nested(&path[i + 1..])));
    }
    Ok(text.to_string())
}

/// `text` without the member at `path`; also without the objects around it
/// that hippo made for it and that are empty now.
pub fn remove(text: &str, path: &[&str]) -> Result<String> {
    if skip(text, 0) == text.len() {
        return Ok(text.to_string());
    }
    let (root, _) = parse_nodes(text)?;
    let Some(node) = find(&root, &path[..path.len() - 1]) else { return Ok(text.to_string()) };
    let Some(members) = &node.members else { return Ok(text.to_string()) };
    let Some(i) = members.iter().rposition(|m| m.key == path[path.len() - 1]) else {
        return Ok(text.to_string());
    };
    let (mut start, mut end) = (members[i].start, members[i].value.span.end);
    let mut out = text.to_string();
    // The comma after it, or else the one before it.
    let after = skip(text, end);
    let comma_after = text[after..].starts_with(',');
    if comma_after {
        if text[end..after].trim().is_empty() {
            end = after + 1;
        } else {
            out.remove(after);
        }
    }
    let line = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let tail = text[end..].trim_start_matches([' ', '\t']);
    let alone = text[line..start].trim().is_empty() && (tail.starts_with(['\n', '\r']) || tail.is_empty());
    if alone && line > 0 {
        start = line - 1;
        if text[..start].ends_with('\r') {
            start -= 1;
        }
        end = text.len() - tail.len();
    } else if comma_after && text[end..].starts_with(' ') {
        end += 1;
    }
    out.replace_range(start..end, "");
    if !comma_after && i > 0 {
        let comma = skip(text, members[i - 1].value.span.end);
        if text[comma..].starts_with(',') {
            out.remove(comma);
        }
    }
    // `{}` or `[]` with only space between: it is empty now. One that
    // was there before hippo had its entry put in place, not on a new line.
    if members.len() == 1 && alone {
        let close = node.span.end - (text.len() - out.len()) - 1;
        if out[node.span.start + 1..close].trim().is_empty() {
            out.replace_range(node.span.start + 1..close, "");
            if path.len() > 1 {
                return remove(&out, &path[..path.len() - 1]);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ours() -> Value {
        json!({"command": "/opt/bin/hippo", "args": ["serve"]})
    }

    #[test]
    fn set_and_remove_give_back_the_file_byte_for_byte() {
        for mine in [
            "{\n  // my servers\n  \"mcpServers\": {\n    \"gh\": {\"command\": \"gh-mcp\"}, // keep\n  },\n  \"theme\": \"x\" /* dark */\n}\n",
            "{\r\n\t\"mcpServers\": {\r\n\t\t\"gh\": {}\r\n\t}\r\n}\r\n",
            "{\n  \"mcpServers\": {}\n}\n",
            "{\n  \"mcpServers\": {\n    // none yet\n  }\n}\n",
            "{\"mcpServers\": {\"gh\": {}}, \"a\": [1, 2]}",
            "{\n  \"a\": 1\n}\n",
            "{\"a\": 1}",
            "{}\n",
        ] {
            let added = set(mine, &["mcpServers", "hippo"], &ours()).unwrap();
            let v = parse(&added).unwrap();
            assert_eq!(v["mcpServers"]["hippo"], ours(), "{added}");
            let mut before = parse(mine).unwrap();
            before["mcpServers"]["hippo"] = ours();
            assert_eq!(v, before, "{added}");
            assert_eq!(set(&added, &["mcpServers", "hippo"], &ours()).unwrap(), added, "twice");
            assert_eq!(remove(&added, &["mcpServers", "hippo"]).unwrap(), mine, "{added}");
        }
    }

    #[test]
    fn items_of_a_list_go_in_first_and_come_out_again() {
        let item = json!({"hooks": [{"command": "x"}]});
        for mine in [
            "{\n  // mine\n  \"hooks\": {\n    \"Stop\": [\n      {\"a\": 1} // keep\n    ]\n  }\n}\n",
            "{\"hooks\": {\"Stop\": []}}",
            "{\n  \"hooks\": {}\n}\n",
            "{\n  \"a\": 1\n}\n",
        ] {
            let added = prepend(mine, &["hooks", "Stop"], &item).unwrap();
            assert_eq!(parse(&added).unwrap()["hooks"]["Stop"][0], item, "{added}");
            assert_eq!(remove(&added, &["hooks", "Stop", "0"]).unwrap(), mine, "{added}");
        }
        assert!(prepend("{\"s\": {}}", &["s"], &item).is_err());
    }

    #[test]
    fn a_new_file_is_plain_json_and_empties_again() {
        let new = set("", &["mcp", "servers", "hippo"], &ours()).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&new).unwrap()["mcp"]["servers"]["hippo"], ours());
        assert_eq!(remove(&new, &["mcp", "servers", "hippo"]).unwrap(), "{}\n");
    }

    #[test]
    fn an_entry_that_moved_to_the_end_leaves_no_comma() {
        let t = "{\n  \"s\": {\n    \"a\": 1,\n    \"hippo\": 2\n  }\n}\n";
        assert_eq!(remove(t, &["s", "hippo"]).unwrap(), "{\n  \"s\": {\n    \"a\": 1\n  }\n}\n");
        let t = "{\"s\": {\"a\": 1, /* why */ \"hippo\": 2}}";
        assert_eq!(parse(&remove(t, &["s", "hippo"]).unwrap()).unwrap(), json!({"s": {"a": 1}}));
    }

    #[test]
    fn a_changed_value_keeps_the_rest_of_the_line() {
        let t = "{\n  \"s\": {\n    \"hippo\": \"old\" // mine\n  }\n}\n";
        assert_eq!(set(t, &["s", "hippo"], &json!("new")).unwrap(), t.replace("old", "new"));
    }

    #[test]
    fn what_is_not_json_is_refused() {
        assert!(set("{\"a\": ", &["s", "x"], &json!(1)).is_err());
        assert!(set("{\"s\": 3}", &["s", "x"], &json!(1)).is_err());
        assert!(set("[1]", &["s"], &json!(1)).is_err());
        assert!(parse("{\"a\": 1} x").is_err());
        assert!(parse("{'a': 1}").is_err());
        assert_eq!(parse("// nothing\n").unwrap(), json!({}));
    }
}
