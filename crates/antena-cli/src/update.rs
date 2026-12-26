//! `check-update`: asks GitHub whether a newer version of this tool exists.
//!
//! It runs only when the user types the command, reads the release list (or, with no release,
//! the tag list) of this repository and downloads or installs nothing. The request is made by the
//! system `curl`: no HTTP dependency, and the core library stays free of networking.

use std::process::Command;

/// The only host contacted.
const HOST: &str = "api.github.com";
/// `https://github.com/<owner>/<name>`, from the workspace manifest.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const USER_AGENT: &str = concat!(env!("CARGO_BIN_NAME"), "/", env!("CARGO_PKG_VERSION"));

/// Runs the command: says which host it contacts, then prints the outcome.
pub fn run() {
    println!("Contacting {HOST}; GitHub will see your IP address.");
    match check(env!("CARGO_PKG_VERSION"), get) {
        Ok(verdict) => println!("{verdict}"),
        Err(error) => {
            eprintln!("could not check for updates: {error}");
            std::process::exit(1);
        }
    }
}

/// Asks for the releases and, only if none is usable, for the tags.
fn check(current: &str, get: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    if let Some(release) = newest(&get("releases?per_page=20")?, "tag_name")? {
        return Ok(verdict(Some(release), "releases", current));
    }
    let tag = newest(&get("tags?per_page=30")?, "name")?;
    Ok(verdict(tag, "tags", current))
}

/// One GET through the system `curl`; returns the body of a `200` answer.
fn get(path: &str) -> Result<String, String> {
    let slug = REPOSITORY.trim_start_matches("https://github.com/");
    let output = Command::new("curl")
        .args(["--silent", "--show-error", "--proto", "=https"])
        .args(["--connect-timeout", "10", "--max-time", "30"])
        .args(["--header", "Accept: application/vnd.github+json"])
        .args(["--user-agent", USER_AGENT, "--write-out", "\n%{http_code}"])
        .arg(format!("https://{HOST}/repos/{slug}/{path}"))
        .output()
        .map_err(|e| format!("cannot run curl ({e}); see {REPOSITORY}/releases"))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "cannot reach {HOST}, are you offline? ({})",
            why.trim()
        ));
    }
    body_of(&String::from_utf8_lossy(&output.stdout))
}

/// Splits what `curl --write-out` printed: the body, a newline, the HTTP status.
fn body_of(answer: &str) -> Result<String, String> {
    match answer.rsplit_once('\n') {
        Some((body, "200")) => Ok(body.to_owned()),
        Some((_, code @ ("403" | "429"))) => Err(format!(
            "{HOST} refused the request (HTTP {code}, probably its rate limit); try again later"
        )),
        Some((_, code)) => Err(format!("{HOST} answered HTTP {code}")),
        None => Err(format!("unexpected answer from {HOST}")),
    }
}

/// The line to print for the newest published tag (if any), seen from version `current`.
fn verdict(newest: Option<(Version, String)>, page: &str, current: &str) -> String {
    match newest {
        None => format!("No published version found: {REPOSITORY}/{page}"),
        Some((version, tag)) if Version::parse(current).is_some_and(|c| version > c) => {
            let tag = tag.strip_prefix('v').unwrap_or(&tag);
            format!("Version {tag} is available: {REPOSITORY}/{page}")
        }
        Some(_) => format!("You have the newest version ({current})."),
    }
}

/// The highest version in an answer from `…/releases` (`key` = `tag_name`) or `…/tags` (`name`):
/// drafts are skipped, pre-releases count, tags that are not versions are ignored.
fn newest(body: &str, key: &str) -> Result<Option<(Version, String)>, String> {
    let Some(Json::List(items)) = Json::parse(body) else {
        return Err(format!("unexpected answer from {HOST}"));
    };
    Ok(items
        .iter()
        .filter(|item| !matches!(item.field("draft"), Some(Json::Bool(true))))
        .filter_map(|item| match item.field(key) {
            Some(Json::Text(tag)) => Some((Version::parse(tag)?, tag.clone())),
            _ => None,
        })
        .max_by(|a, b| a.0.cmp(&b.0)))
}

/// Semantic-version precedence, in the derived field order: the numbers, then a final release
/// above its pre-releases, then the pre-release parts (numbers as numbers: `alpha.10` > `alpha.9`).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    numbers: Vec<u64>,
    is_final: bool,
    pre: Vec<Part>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Number(u64),
    Text(String),
}

impl Version {
    /// Reads `v?<digit>…`; anything else (`engine-v1.0`, `nightly`) is not a version.
    fn parse(tag: &str) -> Option<Self> {
        let tag = tag.strip_prefix('v').unwrap_or(tag);
        let tag = tag.split_once('+').map_or(tag, |(version, _build)| version);
        let (numbers, pre) = match tag.split_once('-') {
            Some((numbers, pre)) => (numbers, Some(pre)),
            None => (tag, None),
        };
        let mut numbers = numbers
            .split('.')
            .map(|n| n.parse().ok())
            .collect::<Option<Vec<u64>>>()?;
        // `1.0` and `1.0.0` are the same version.
        while numbers.last() == Some(&0) {
            numbers.pop();
        }
        let is_final = pre.is_none();
        let pre = pre.map_or_else(Vec::new, |pre| {
            pre.split('.')
                .map(|p| {
                    p.parse()
                        .map_or_else(|_| Part::Text(p.to_owned()), Part::Number)
                })
                .collect()
        });
        Some(Self {
            numbers,
            is_final,
            pre,
        })
    }
}

/// As much JSON as GitHub's answer needs, so that there is no dependency.
enum Json {
    /// `null` or a number: never looked at.
    Other,
    Bool(bool),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    fn parse(text: &str) -> Option<Self> {
        Reader(text.chars().peekable()).value(0)
    }

    fn field(&self, key: &str) -> Option<&Self> {
        match self {
            Json::Map(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

struct Reader<'a>(std::iter::Peekable<std::str::Chars<'a>>);

impl Reader<'_> {
    /// The next character that is not white space.
    fn token(&mut self) -> Option<char> {
        self.0.find(|c| !c.is_whitespace())
    }

    /// Reads `wanted` if it is the next token.
    fn eat(&mut self, wanted: char) -> bool {
        while self.0.next_if(|c| c.is_whitespace()).is_some() {}
        self.0.next_if_eq(&wanted).is_some()
    }

    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        match self.token()? {
            '"' => self.text().map(Json::Text),
            '[' => {
                let mut items = Vec::new();
                while !self.eat(']') {
                    items.push(self.value(depth + 1)?);
                    self.eat(',');
                }
                Some(Json::List(items))
            }
            '{' => {
                let mut fields = Vec::new();
                while !self.eat('}') {
                    if !self.eat('"') {
                        return None;
                    }
                    let key = self.text()?;
                    if !self.eat(':') {
                        return None;
                    }
                    fields.push((key, self.value(depth + 1)?));
                    self.eat(',');
                }
                Some(Json::Map(fields))
            }
            first => self.word(first),
        }
    }

    /// `true`, `false`, `null` or a number, starting with `first`.
    fn word(&mut self, first: char) -> Option<Json> {
        let mut word = String::from(first);
        while let Some(c) = self
            .0
            .next_if(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c))
        {
            word.push(c);
        }
        match word.as_str() {
            "true" => Some(Json::Bool(true)),
            "false" => Some(Json::Bool(false)),
            "null" => Some(Json::Other),
            number if number.parse::<f64>().is_ok() => Some(Json::Other),
            _ => None,
        }
    }

    /// The rest of a string whose opening quote was already read.
    fn text(&mut self) -> Option<String> {
        let mut text = String::new();
        loop {
            match self.0.next()? {
                '"' => return Some(text),
                '\\' => text.push(match self.0.next()? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let mut code = 0;
                        for _ in 0..4 {
                            code = code * 16 + self.0.next()?.to_digit(16)?;
                        }
                        // Surrogate halves do not occur in version tags.
                        char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
                    }
                    other => other,
                }),
                c => text.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASES: &str = r#"[
      {"tag_name": "v9.0.0", "draft": true},
      {"tag_name": "engine-v8.0.0", "draft": false},
      {"tag_name": "v0.1.0-alpha.9", "draft": false, "prerelease": true},
      {"tag_name": "v0.1.0-alpha.10", "draft": false, "prerelease": true, "id": 449836134,
       "body": "\"quotes\", a \\ backslash, \u00e9\r\n[x] {y} \"tag_name\": \"v7.0.0\"",
       "author": {"login": "x", "site_admin": false, "email": null}, "assets": []}
    ]"#;
    const TAGS: &str =
        r#"[{"name":"v0.0.9"},{"name":"nightly"},{"name":"v0.1.0","commit":{"sha":"ab"}}]"#;

    fn v(tag: &str) -> Version {
        Version::parse(tag).expect(tag)
    }

    #[test]
    fn versions_follow_semver_precedence() {
        let ascending = [
            "0.0.9",
            "0.1.0-alpha",
            "0.1.0-alpha.9",
            "0.1.0-alpha.10",
            "0.1.0-alpha.beta",
            "0.1.0-beta",
            "0.1.0-rc.1",
            "0.1.0",
            "0.9.9",
            "0.10.0",
            "1.0.0",
        ];
        for pair in ascending.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{pair:?}");
        }
        assert_eq!(v("v1.0"), v("1.0.0+build.7"));
        for other in ["engine-v1.0.0", "nightly", "v", "1.x", ""] {
            assert!(Version::parse(other).is_none(), "{other}");
        }
    }

    #[test]
    fn newest_skips_drafts_and_tags_that_are_not_versions() {
        let release = newest(RELEASES, "tag_name").unwrap().unwrap();
        assert_eq!(release.1, "v0.1.0-alpha.10");
        assert_eq!(newest(TAGS, "name").unwrap().unwrap().1, "v0.1.0");
        assert_eq!(newest("[]", "tag_name").unwrap(), None);
        for bad in [r#"{"message": "Not Found"}"#, "<html>", "", "[{", "[,]"] {
            assert!(newest(bad, "tag_name").is_err(), "{bad}");
        }
    }

    #[test]
    fn a_newer_version_is_named_with_its_page() {
        let releases = |_: &str| Ok(RELEASES.to_owned());
        assert_eq!(
            check("0.1.0-alpha.2", releases).unwrap(),
            format!("Version 0.1.0-alpha.10 is available: {REPOSITORY}/releases")
        );
        for current in ["0.1.0-alpha.10", "0.1.0", "1.0.0"] {
            assert_eq!(
                check(current, releases).unwrap(),
                format!("You have the newest version ({current}).")
            );
        }
    }

    #[test]
    fn tags_are_used_only_without_releases() {
        let get = |path: &str| {
            Ok(if path.starts_with("releases") {
                "[]".to_owned()
            } else {
                TAGS.to_owned()
            })
        };
        assert_eq!(
            check("0.0.9", get).unwrap(),
            format!("Version 0.1.0 is available: {REPOSITORY}/tags")
        );
        assert_eq!(
            check("0.0.9", |_| Ok("[]".to_owned())).unwrap(),
            format!("No published version found: {REPOSITORY}/tags")
        );
        assert_eq!(
            check("0.0.9", |_| Err("offline".to_owned())),
            Err("offline".to_owned())
        );
    }

    #[test]
    fn only_a_200_answer_has_a_body() {
        assert_eq!(body_of("[]\n\n200").unwrap(), "[]\n");
        assert!(body_of("{}\n403").unwrap_err().contains("rate limit"));
        assert!(body_of("{}\n404").unwrap_err().contains("HTTP 404"));
        assert!(body_of("").is_err());
    }
}
