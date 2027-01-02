//! Count physical source lines. Local and Git trees use the same lexer and ignore rules.
pub mod catalog;
mod git;
pub use git::{scan_if_changed, scan_repository_limited};
mod ignore;
mod json;
pub use json::{METHOD, snapshot};
mod lex;
pub use lex::is_data_language;

use ignore::Rules;
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub code: u64,
    pub comments: u64,
    pub blank: u64,
    pub files: u64,
}

impl std::ops::AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        self.code += other.code;
        self.comments += other.comments;
        self.blank += other.blank;
        self.files += other.files;
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub languages: BTreeMap<&'static str, Counts>,
    /// Everything counted. Equal to `code_total + data_total`.
    pub total: Counts,
    /// Programming languages only; this is what the ranking uses.
    pub code_total: Counts,
    /// Data and config formats: JSON, YAML, TOML, XML, INI, CSV.
    pub data_total: Counts,
}

impl Stats {
    fn record(&mut self, path: &str, data: &[u8]) {
        if let Some((language, counts)) = lex::count(path, data) {
            *self.languages.entry(language).or_default() += counts;
            self.total += counts;
            if lex::is_data_language(language) {
                self.data_total += counts;
            } else {
                self.code_total += counts;
            }
        }
    }
}

pub fn scan_directory(root: &Path) -> io::Result<Stats> {
    let mut stats = Stats::default();
    visit(root, &mut String::new(), &mut Rules::default(), &mut stats)?;
    Ok(stats)
}

fn visit(dir: &Path, path: &mut String, rules: &mut Rules, stats: &mut Stats) -> io::Result<()> {
    let ignore = dir.join(".gitignore");
    let scoped = match ignore.symlink_metadata() {
        Ok(meta) => meta.is_file(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    if scoped {
        rules.push(path, &fs::read(ignore)?);
    }
    let prefix = path.len();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if name == ".git" || kind.is_symlink() {
            continue;
        }
        if prefix != 0 {
            path.push('/');
        }
        path.push_str(&name.to_string_lossy());
        if !rules.ignored(path, kind.is_dir()) {
            if kind.is_dir() {
                visit(&entry.path(), path, rules, stats)?;
            } else if kind.is_file() && lex::candidate(path) {
                stats.record(path, &fs::read(entry.path())?);
            }
        }
        path.truncate(prefix);
    }
    if scoped {
        rules.pop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_tree_prunes_ignored_directories_and_skips_links() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("howmanylines-local-{}", std::process::id()));
        fs::create_dir(&root)?;
        for name in ["src", "build", ".git"] {
            fs::create_dir(root.join(name))?;
            fs::write(root.join(name).join("lib.rs"), "// c\n\nfn f() {}")?;
        }
        fs::write(root.join(".gitignore"), "build/\n*.c\n")?;
        fs::write(root.join("src/.gitignore"), "!ok.c\n")?;
        fs::write(root.join("src/ok.c"), "int x; /* mixed */\n")?;
        fs::write(root.join("src/ignored.c"), "int y;")?;
        fs::write(root.join("theme.json"), "{\n}\n")?;
        fs::write(root.join("config.toml"), "# c\nx = 1\n")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, root.join("loop"))?;
        let stats = scan_directory(&root);
        fs::remove_dir_all(&root)?;
        let stats = stats?;
        assert_eq!(
            stats.total,
            Counts {
                files: 4,
                code: 5,
                comments: 2,
                blank: 1
            }
        );
        assert_eq!(
            stats.code_total,
            Counts {
                files: 2,
                code: 2,
                comments: 1,
                blank: 1
            }
        );
        assert_eq!(
            stats.data_total,
            Counts {
                files: 2,
                code: 3,
                comments: 1,
                blank: 0
            }
        );
        Ok(())
    }

    #[test]
    fn gitattributes_do_not_hide_files() -> io::Result<()> {
        // All lines of all languages count, not only what the
        // repository author left detectable.
        let root = std::env::temp_dir().join(format!("howmanylines-attrs-{}", std::process::id()));
        fs::create_dir_all(root.join("vendor"))?;
        fs::write(root.join("main.rs"), "fn main() {}\n")?;
        fs::write(root.join("vendor/lib.rs"), "pub fn x() {}\n")?;
        fs::write(root.join("notes.rs"), "fn y() {}\n")?;
        fs::write(
            root.join(".gitattributes"),
            "vendor/ linguist-vendored\nnotes.rs linguist-language=Python\nmain.rs linguist-detectable=false\n",
        )?;
        let stats = scan_directory(&root);
        fs::remove_dir_all(&root)?;
        let stats = stats?;
        assert_eq!(stats.languages.get("Rust").map(|c| c.files), Some(3));
        assert!(!stats.languages.contains_key("Python"));
        Ok(())
    }
}
