//! The JSON the package writes: the manifest and the options of the service worker and the page
//! script. The values are strings, booleans and lists of them, so a small writer does the job.

use std::fmt::Write as _;

const INDENT: &str = "    ";

/// `value` as a quoted JSON string.
pub(crate) fn string(value: &str) -> String {
    let mut json = String::with_capacity(value.len() + 2);
    json.push('"');
    for character in value.chars() {
        match character {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            '\u{08}' => json.push_str("\\b"),
            '\u{0c}' => json.push_str("\\f"),
            // Keeps `</script>` and `<!--` out of JSON printed inside a `<script>` tag.
            '<' => json.push_str("\\u003c"),
            control if control < ' ' => {
                let _ = write!(json, "\\u{:04x}", u32::from(control));
            }
            character => json.push(character),
        }
    }
    json.push('"');
    json
}

/// A JSON array of strings, on one line.
pub(crate) fn list<S: AsRef<str>>(values: &[S]) -> String {
    let values: Vec<String> = values.iter().map(|value| string(value.as_ref())).collect();
    format!("[{}]", values.join(", "))
}

/// A JSON object, one member per line, indented for how deep it's nested. Optional members and
/// empty lists are left out.
#[derive(Debug)]
pub(crate) struct Object {
    depth: usize,
    members: Vec<String>,
}

impl Object {
    /// An object nested `depth` levels deep: `0` for a document, `2` for an object in a list
    /// that's a member of the document.
    pub(crate) fn new(depth: usize) -> Self {
        Self {
            depth,
            members: Vec::new(),
        }
    }

    fn member(mut self, key: &str, value: &str) -> Self {
        self.members.push(format!("{}: {value}", string(key)));
        self
    }

    pub(crate) fn string(self, key: &str, value: &str) -> Self {
        self.member(key, &string(value))
    }

    /// The member when `value` is set and isn't blank.
    pub(crate) fn optional(self, key: &str, value: Option<&str>) -> Self {
        match value.filter(|value| !value.trim().is_empty()) {
            Some(value) => self.string(key, value),
            None => self,
        }
    }

    pub(crate) fn boolean(self, key: &str, value: bool) -> Self {
        self.member(key, if value { "true" } else { "false" })
    }

    /// The member when the list isn't empty.
    pub(crate) fn list<S: AsRef<str>>(self, key: &str, values: &[S]) -> Self {
        if values.is_empty() {
            return self;
        }
        self.member(key, &list(values))
    }

    /// A list of objects, which `object` writes at the depth it's given. The member is left out
    /// when the list is empty.
    pub(crate) fn objects<T>(self, key: &str, items: &[T], object: impl Fn(&T, usize) -> String) -> Self {
        if items.is_empty() {
            return self;
        }
        let items: Vec<String> = items.iter().map(|item| object(item, self.depth + 2)).collect();
        let array = block(&items, '[', ']', self.depth + 1);
        self.member(key, &array)
    }

    pub(crate) fn finish(self) -> String {
        block(&self.members, '{', '}', self.depth)
    }
}

fn block(lines: &[String], open: char, close: char, depth: usize) -> String {
    if lines.is_empty() {
        return format!("{open}{close}");
    }
    let inner = INDENT.repeat(depth + 1);
    let lines: Vec<String> = lines.iter().map(|line| format!("{inner}{line}")).collect();
    format!("{open}\n{}\n{}{close}", lines.join(",\n"), INDENT.repeat(depth))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_strings() {
        assert_eq!(string("plain"), r#""plain""#);
        assert_eq!(string(r#"say "hi" \ bye"#), r#""say \"hi\" \\ bye""#);
        assert_eq!(string("line\nbreak\ttab\r"), r#""line\nbreak\ttab\r""#);
        assert_eq!(string("\u{0}\u{1f}\u{08}\u{0c}"), r#""\u0000\u001f\b\f""#);
        assert_eq!(string("café ✓ </script>"), r#""café ✓ \u003c/script>""#);
    }

    #[test]
    fn writes_lists() {
        assert_eq!(list(&["/a", "/b"]), r#"["/a", "/b"]"#);
        assert_eq!(list::<&str>(&[]), "[]");
    }

    #[test]
    fn writes_nested_objects_and_leaves_out_unset_members() {
        let json = Object::new(0)
            .string("name", "App")
            .optional("short_name", None)
            .optional("description", Some("  "))
            .optional("lang", Some("en"))
            .list::<&str>("categories", &[])
            .list("display_override", &["standalone"])
            .boolean("debug", false)
            .objects("icons", &["/icon.png"], |src, depth| {
                Object::new(depth).string("src", src).finish()
            })
            .objects("shortcuts", &[] as &[&str], |_, _| unreachable!())
            .finish();

        assert_eq!(
            json,
            "{\n    \"name\": \"App\",\n    \"lang\": \"en\",\n    \"display_override\": [\"standalone\"],\n    \"debug\": false,\n    \"icons\": [\n        {\n            \"src\": \"/icon.png\"\n        }\n    ]\n}"
        );
        assert_eq!(Object::new(0).finish(), "{}");
    }
}
