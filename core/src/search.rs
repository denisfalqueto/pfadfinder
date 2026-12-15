use crate::{files::Entry, projects::Catalog};
use std::{cmp::Reverse, path::Path};
pub fn score(text: &str, q: &str) -> Option<i64> {
    if q.is_empty() {
        return Some(0);
    }
    let mut chars = q.chars();
    let mut wanted = chars.next()?;
    let mut points = 0;
    let mut prev = None;
    let mut boundary = true;
    for (i, c) in text.chars().enumerate() {
        if c == wanted {
            points += if prev == Some(i) {
                18
            } else if boundary {
                16
            } else {
                3
            };
            prev = Some(i + 1);
            if let Some(n) = chars.next() {
                wanted = n
            } else {
                return Some(points - i as i64 - text.len() as i64 / 5);
            }
        }
        boundary = !c.is_alphanumeric();
    }
    None
}
pub fn rank(path: &str, q: &str) -> Option<i64> {
    let name = path.rsplit('/').next()?.to_lowercase();
    score(&name, q)
        .map(|s| s + 100 + if name == q { 200 } else { 0 })
        .or_else(|| score(&path.to_lowercase(), q))
}
pub fn catalog_hits(c: &Catalog, term: &str) -> Vec<(String, bool, bool)> {
    let q = term.trim().to_lowercase();
    let search = Search::parse(&q);
    let mut hits = vec![];
    for (p, dir) in &c.paths {
        let project = *dir && c.projects.contains(Path::new(p));
        if q.is_empty() && !project {
            continue;
        }
        if let Some(n) = search.score_path(p, *dir) {
            hits.push((Reverse(n + if project { 30 } else { 0 }), p, *dir, project))
        }
    }
    hits.sort_unstable();
    hits.into_iter()
        .take(35)
        .map(|(_, p, d, r)| (p.clone(), d, r))
        .collect()
}
struct Search<'a> {
    words: Vec<&'a str>,
    ext: Option<&'a str>,
    within: Option<&'a str>,
}
impl<'a> Search<'a> {
    fn parse(q: &'a str) -> Self {
        let mut words = vec![];
        let mut ext = None;

        let mut within = None;
        let mut tokens = q.split_whitespace();
        while let Some(word) = tokens.next() {
            if let Some(value) = word.strip_prefix("ext:") {
                let suffix = if value.is_empty() {
                    tokens.next().unwrap_or("")
                } else {
                    value
                };
                ext = Some(suffix.trim_start_matches('.'))
            } else if let Some(value) = word.strip_prefix("in:") {
                within = Some(value)
            } else {
                words.push(word)
            }
        }

        Self { words, ext, within }
    }
    fn score_path(&self, path: &str, folder: bool) -> Option<i64> {
        if let Some(ext) = self.ext
            && (folder || !Path::new(path).extension()?.eq_ignore_ascii_case(ext))
        {
            return None;
        }
        if let Some(dir) = self.within
            && !path.rsplit_once('/')?.0.to_lowercase().contains(dir)
        {
            return None;
        }
        self.words.iter().map(|w| rank(path, w)).sum()
    }
}

pub fn filter(files: &[Entry], term: &str, view: &str, offset: usize) -> Vec<Entry> {
    filter_page(files, term, view, offset, 201)
}
pub fn filter_page(
    files: &[Entry],
    term: &str,
    view: &str,
    offset: usize,
    limit: usize,
) -> Vec<Entry> {
    let q = term.to_lowercase();
    let mut search = Search::parse(&q);
    let mut min = 0;
    search.words.retain(|word| {
        if let Some(value) = word.strip_prefix("size:>") {
            let digits = value.trim_end_matches(char::is_alphabetic);
            let unit = match &value[digits.len()..] {
                "kb" => 1000,
                "mb" => 1000000,
                "gb" => 1000000000,
                _ => 1,
            };
            min = digits
                .parse::<i64>()
                .unwrap_or(0)
                .saturating_mul(unit)
                .saturating_add(1);

            false
        } else {
            true
        }
    });
    let mut hits = vec![];
    for f in files {
        if f.bytes < min || view == "images" && f.image == 0 || view == "largest" && f.folder != 0 {
            continue;
        }
        if let Some(n) = search.score_path(&f.path, f.folder != 0) {
            hits.push((Reverse(if view == "largest" { f.bytes } else { n }), f))
        }
    }
    hits.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.path.cmp(&b.1.path)));
    hits.into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_, f)| f.clone())
        .collect()
}
