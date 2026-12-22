use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::model::{Mistake, Rule};

const DATA_DIR: &str = ".lintrospect";
const MISTAKES_FILE: &str = "mistakes.jsonl";
const RULES_FILE: &str = "rules.json";

#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn current() -> Result<Self> {
        let root = std::env::current_dir().context("could not determine current directory")?;
        Ok(Self { root })
    }

    pub fn data_dir(&self) -> PathBuf {
        self.root.join(DATA_DIR)
    }

    pub fn mistakes_path(&self) -> PathBuf {
        self.data_dir().join(MISTAKES_FILE)
    }

    pub fn rules_path(&self) -> PathBuf {
        self.data_dir().join(RULES_FILE)
    }

    pub fn load_mistakes(&self) -> Result<Vec<Mistake>> {
        let path = self.mistakes_path();
        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(error).with_context(|| format!("failed to read {}", path.display()));
            }
        };

        let mut mistakes = Vec::new();
        for (index, line) in contents.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let mistake: Mistake = serde_json::from_str(line).with_context(|| {
                format!("invalid JSON in {} at line {}", path.display(), index + 1)
            })?;
            mistakes.push(mistake);
        }
        Ok(mistakes)
    }

    pub fn append_mistake(&self, mistake: &Mistake) -> Result<()> {
        let data_dir = self.data_dir();
        fs::create_dir_all(&data_dir)
            .with_context(|| format!("failed to create {}", data_dir.display()))?;
        let path = self.mistakes_path();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .with_context(|| format!("failed to open {} for appending", path.display()))?;
        let line = serde_json::to_string(mistake).context("failed to serialize mistake")?;
        writeln!(file, "{line}")
            .with_context(|| format!("failed to append to {}", path.display()))?;
        Ok(())
    }

    pub fn load_rules(&self) -> Result<Vec<Rule>> {
        let path = self.rules_path();
        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(error).with_context(|| format!("failed to read {}", path.display()));
            }
        };
        let rules: Vec<Rule> = serde_json::from_str(&contents)
            .with_context(|| format!("invalid JSON in {}", path.display()))?;
        Ok(rules)
    }

    pub fn save_rules(&self, rules: &[Rule]) -> Result<()> {
        let data_dir = self.data_dir();
        fs::create_dir_all(&data_dir)
            .with_context(|| format!("failed to create {}", data_dir.display()))?;
        let path = self.rules_path();
        let temp_path = data_dir.join(format!("{RULES_FILE}.tmp"));
        let mut contents =
            serde_json::to_string_pretty(rules).context("failed to serialize rules")?;
        contents.push('\n');
        fs::write(&temp_path, contents)
            .with_context(|| format!("failed to write {}", temp_path.display()))?;
        if let Err(error) = fs::rename(&temp_path, &path) {
            let _ = fs::remove_file(&temp_path);
            return Err(error).with_context(|| format!("failed to replace {}", path.display()));
        }
        Ok(())
    }
}
