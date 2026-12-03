//! The guides under `docs/`: the README lists every one of them in both languages, and a
//! Hungarian guide holds the same code as its English pair.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The pairs of guides the README's Documentation table lists: the English one, then the
/// Hungarian one, each by its path from the repository's root.
fn listed_pairs() -> Vec<(String, String)> {
    let readme = fs::read_to_string(root().join("README.md")).expect("the README is there");

    readme
        .lines()
        .filter(|line| line.starts_with('|'))
        .filter_map(|line| Some((link(line, "docs/en/")?, link(line, "docs/hu/")?)))
        .collect()
}

/// The target of the first link of a line that leads into the given directory.
fn link(line: &str, directory: &str) -> Option<String> {
    let start = line.find(&format!("]({directory}"))? + 2;
    let length = line[start..].find(')')?;

    Some(line[start..start + length].to_owned())
}

/// The guides of a language, each by its path from the repository's root.
fn guides(language: &str) -> BTreeSet<String> {
    fs::read_dir(root().join("docs").join(language))
        .expect("the guides are there")
        .map(|entry| {
            let name = entry.expect("a guide").file_name();

            format!("docs/{language}/{}", name.to_string_lossy())
        })
        .collect()
}

/// The fenced code blocks of a guide, in order.
fn code_blocks(guide: &str) -> Vec<String> {
    let text = fs::read_to_string(root().join(guide))
        .unwrap_or_else(|error| panic!("{guide} cannot be read: {error}"));

    let mut blocks = Vec::new();
    let mut open: Option<String> = None;

    for line in text.lines() {
        let fence = line.starts_with("```");

        match open.take() {
            Some(block) if fence => blocks.push(format!("{block}{line}")),
            Some(block) => open = Some(format!("{block}{line}\n")),
            None if fence => open = Some(format!("{line}\n")),
            None => {}
        }
    }

    assert!(open.is_none(), "{guide} leaves a code block open");

    blocks
}

#[test]
fn the_readme_lists_every_guide_in_both_languages() {
    let pairs = listed_pairs();

    let english: BTreeSet<_> = pairs.iter().map(|(english, _)| english.clone()).collect();
    let hungarian: BTreeSet<_> = pairs
        .iter()
        .map(|(_, hungarian)| hungarian.clone())
        .collect();

    assert_eq!(english, guides("en"));
    assert_eq!(hungarian, guides("hu"));
}

#[test]
fn a_hungarian_guide_holds_the_code_of_its_english_pair() {
    let pairs = listed_pairs();

    assert!(!pairs.is_empty(), "the README lists the guides");

    for (english, hungarian) in pairs {
        let code = code_blocks(&english);

        assert!(!code.is_empty(), "{english} shows code");
        assert_eq!(
            code,
            code_blocks(&hungarian),
            "{hungarian} holds other code than {english}"
        );
    }
}
