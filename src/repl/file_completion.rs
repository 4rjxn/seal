use std::{borrow::Cow, fs, io, path::Path};

use rustyline::{
    Context, Helper,
    completion::{Completer, Pair},
    error::ReadlineError,
    highlight::Highlighter,
    hint::{Hinter, HistoryHinter},
    validate::Validator,
};

use crate::repl::string_traits::EscapeSpaces;

pub struct FileCompletion {
    hinter: HistoryHinter,
}

impl FileCompletion {
    pub fn new() -> Self {
        Self {
            hinter: HistoryHinter::new(),
        }
    }
}

impl Completer for FileCompletion {
    type Candidate = Pair;
    fn complete(
        &self,
        line: &str,
        _pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> Result<(usize, Vec<Pair>), ReadlineError> {
        let total_length = line.len();

        let prefix = line.split_whitespace().last().unwrap_or_default();
        let child = prefix.split("/").last().unwrap_or_default();
        let parent = match prefix.strip_suffix(child) {
            Some(p) => p,
            None => prefix,
        };
        let final_length = total_length - prefix.len();
        let mut matches = Vec::new();
        let path = Path::new(".").join(parent);
        let mut entries = match fs::read_dir(&path) {
            Ok(path) => path
                .map(|res| res.map(|e| e.path()))
                .collect::<Result<Vec<_>, io::Error>>()?,
            Err(_) => {
                vec![]
            }
        };
        entries.sort_by_key(|s| s.to_str().unwrap().len());
        for entry in entries {
            let file_name = entry.file_name();
            let name = file_name.unwrap().to_str().unwrap();
            if prefix.is_empty() {
                let name = name.escape_spaces();
                matches.push(Pair {
                    display: name.to_string(),
                    replacement: name.to_string(),
                });
            } else if name.to_lowercase().starts_with(&child.to_lowercase()) {
                let name = name.escape_spaces();
                matches.push(Pair {
                    display: name.to_string(),
                    replacement: produce_replacement(&path, name, parent.to_string()),
                });
            }
        }
        Ok((final_length, matches))
    }
}

fn produce_replacement(path: &Path, name: String, parent: String) -> String {
    if path.join(&name).is_file() {
        format!("{}{}", parent, name)
    } else {
        format!("{}{}/", parent, name)
    }
}

impl Hinter for FileCompletion {
    type Hint = String;
    fn hint(&self, line: &str, pos: usize, ctx: &Context<'_>) -> Option<String> {
        self.hinter.hint(line, pos, ctx)
    }
}

impl Highlighter for FileCompletion {
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Owned(format!("\x1b[2m{hint}\x1b[0m"))
    }
}

//fn _highlight_words<'l>(line: &'l str) -> String {
//let words = line.split_whitespace();
//let mut highlighted_sting = String::new();
//words.for_each(|word| match get_path_from_env(&word.to_string()) {
//    Ok(_) => highlighted_sting.push_str(&format!("\x1b[1;97m{}\x1b[0m ", word)),
//    Err(_) => match is_builtin(word) {
//        Some(_) => highlighted_sting.push_str(&format!("\x1b[1;93m{}\x1b[0m ", word)),
//        None => highlighted_sting.push_str(&format!("{} ", word)),
//    },
//});
//highlighted_sting
//String::from(line)
//}

impl Validator for FileCompletion {}
impl Helper for FileCompletion {}
