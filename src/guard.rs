use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};

pub const INSTRUCTION_DOCS: &[&str] = &[
    "agents.md",
    "claude.md",
    "gemini.md",
    ".cursorrules",
    ".windsurfrules",
    ".clinerules",
    "copilot-instructions.md",
];

pub fn is_instruction_doc(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            INSTRUCTION_DOCS
                .iter()
                .any(|doc| name.eq_ignore_ascii_case(doc))
        })
}

pub fn validate_enforced_by(path: &Path) -> Result<()> {
    if is_instruction_doc(path) {
        bail!(
            "refusing --enforced-by path {}: agent instruction files cannot enforce rules",
            path.display()
        );
    }

    let metadata = fs::metadata(path).with_context(|| {
        format!(
            "--enforced-by file does not exist or cannot be read: {}",
            path.display()
        )
    })?;
    if !metadata.is_file() {
        bail!("--enforced-by path is not a file: {}", path.display());
    }

    let canonical = fs::canonicalize(path)
        .with_context(|| format!("could not resolve --enforced-by path: {}", path.display()))?;
    if is_instruction_doc(&canonical) {
        bail!(
            "refusing --enforced-by path {}: it resolves to an agent instruction file",
            path.display()
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_project(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before UNIX epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "lintrospect-guard-{name}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp project");
        dir
    }

    #[test]
    fn rejects_instruction_doc_paths_case_insensitively() {
        for doc in INSTRUCTION_DOCS {
            assert!(is_instruction_doc(Path::new(doc)), "{doc}");
            let upper = doc.to_ascii_uppercase();
            assert!(is_instruction_doc(Path::new(&upper)), "{upper}");
        }
        assert!(is_instruction_doc(Path::new("docs/AGENTS.md")));
        assert!(is_instruction_doc(Path::new("./CLAUDE.md")));
        assert!(is_instruction_doc(&Path::new("nested").join("Gemini.MD")));
        assert!(is_instruction_doc(Path::new(
            ".github/copilot-instructions.md"
        )));
    }

    #[test]
    fn allows_ordinary_check_files() {
        for candidate in [
            "tests/error_handling.rs",
            "clippy.toml",
            "eslint.config.js",
            "docs/README.md",
        ] {
            assert!(!is_instruction_doc(Path::new(candidate)), "{candidate}");
        }
    }

    #[test]
    fn validate_rejects_instruction_docs_missing_files_and_directories() {
        let root = temp_project("validate");
        fs::create_dir_all(root.join("tests")).expect("create tests dir");
        fs::write(root.join("AGENTS.md"), "agent instructions").expect("write AGENTS.md");
        fs::write(root.join("tests/error_handling.rs"), "// check").expect("write check file");

        let doc_error = validate_enforced_by(&root.join("AGENTS.md"))
            .expect_err("instruction docs must be rejected");
        assert!(doc_error.to_string().contains("instruction"));
        assert!(validate_enforced_by(&root.join("tests/error_handling.rs")).is_ok());
        assert!(validate_enforced_by(&root.join("tests/missing.rs")).is_err());
        assert!(validate_enforced_by(&root.join("tests")).is_err());

        fs::remove_dir_all(root).expect("remove temp project");
    }
}
