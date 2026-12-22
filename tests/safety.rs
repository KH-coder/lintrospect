use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_lintrospect");

#[derive(Debug, PartialEq, Eq)]
struct FileState {
    bytes: Vec<u8>,
    modified: SystemTime,
}

struct TempProject {
    root: PathBuf,
}

impl TempProject {
    fn new() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before UNIX epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "lintrospect-integration-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("src")).expect("create src dir");
        fs::create_dir_all(root.join("tests")).expect("create tests dir");
        fs::write(
            root.join("AGENTS.md"),
            "# Agent instructions\nDo not edit.\n",
        )
        .expect("write AGENTS.md");
        fs::write(
            root.join("CLAUDE.md"),
            "# Claude instructions\nDo not edit.\n",
        )
        .expect("write CLAUDE.md");
        fs::write(root.join("README.md"), "fixture project\n").expect("write README.md");
        fs::write(root.join("src/main.rs"), "fn main() {}\n").expect("write src/main.rs");
        fs::write(
            root.join("tests/error_handling.rs"),
            "#[test]\nfn handles_errors() {}\n",
        )
        .expect("write tests/error_handling.rs");
        Self { root }
    }

    fn path(&self) -> &Path {
        &self.root
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(BIN)
            .args(args)
            .current_dir(&self.root)
            .output()
            .expect("run lintrospect")
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "status: {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        stdout(output),
        stderr(output)
    );
}

fn snapshot_outside_data_dir(root: &Path) -> BTreeMap<PathBuf, FileState> {
    let mut snapshot = BTreeMap::new();
    collect_files(root, root, &mut snapshot);
    snapshot
}

fn collect_files(root: &Path, dir: &Path, snapshot: &mut BTreeMap<PathBuf, FileState>) {
    for entry in fs::read_dir(dir).expect("read fixture directory") {
        let entry = entry.expect("read fixture entry");
        let path = entry.path();
        let relative = path.strip_prefix(root).expect("strip fixture root");
        if relative == Path::new(".lintrospect") {
            continue;
        }

        let file_type = entry.file_type().expect("fixture file type");
        if file_type.is_dir() {
            collect_files(root, &path, snapshot);
        } else if file_type.is_file() {
            let metadata = entry.metadata().expect("fixture metadata");
            snapshot.insert(
                relative.to_path_buf(),
                FileState {
                    bytes: fs::read(&path).expect("read fixture file"),
                    modified: metadata.modified().expect("fixture modified time"),
                },
            );
        }
    }
}

#[test]
fn full_workflow_only_touches_lintrospect_directory() {
    let project = TempProject::new();
    let before = snapshot_outside_data_dir(project.path());
    let data_dir = project.path().join(".lintrospect");
    let tag = "rust.unwrap-in-prod";
    let expected_prompt = format!(
        "tag \"{tag}\" 已出現 2 次。請建立 lint、type check、test 或改結構去防止，之後執行 register-rule。如果全部都做唔到，請停止並告知用家，由用家自行決定係咪寫入說明檔。\n"
    );

    let first = project.run(&[
        "log",
        "--tag",
        tag,
        "--summary",
        "Used unwrap() in request handler",
        "--source",
        "user-review",
    ]);
    assert_success(&first);
    assert_eq!(stdout(&first), "");
    assert_eq!(stderr(&first), "");

    let check_empty = project.run(&["check"]);
    assert_eq!(check_empty.status.code(), Some(0));
    assert_eq!(stdout(&check_empty), "");

    let second = project.run(&[
        "log",
        "--tag",
        tag,
        "--summary",
        "Used unwrap() again in request handler",
    ]);
    assert_success(&second);
    assert_eq!(stdout(&second), expected_prompt);

    let check_repeated = project.run(&["check"]);
    assert_eq!(check_repeated.status.code(), Some(1));
    let check_repeated_out = stdout(&check_repeated);
    assert!(
        check_repeated_out.contains(&format!("{tag}: 2 (no rule)")),
        "unexpected check output:\n{check_repeated_out}"
    );

    for (rule_id, doc) in [("rule-agents", "AGENTS.md"), ("rule-claude", "CLAUDE.md")] {
        let rejected = project.run(&[
            "register-rule",
            "--id",
            rule_id,
            "--tag",
            tag,
            "--enforced-by",
            doc,
            "--description",
            "Handlers must not unwrap",
        ]);
        assert_eq!(rejected.status.code(), Some(1));
        assert!(
            stderr(&rejected).contains("instruction"),
            "unexpected rejection stderr:\n{}",
            stderr(&rejected)
        );
        assert!(!data_dir.join("rules.json").exists());
    }

    let registered = project.run(&[
        "register-rule",
        "--id",
        "rule-no-unwrap",
        "--tag",
        tag,
        "--enforced-by",
        "tests/error_handling.rs",
        "--description",
        "Malformed input must return 400, never panic",
    ]);
    assert_success(&registered);
    assert!(stdout(&registered).contains("rule-no-unwrap"));

    let rules: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(data_dir.join("rules.json")).expect("read rules.json"),
    )
    .expect("parse rules.json");
    let rules = rules.as_array().expect("rules.json is an array");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0]["id"], "rule-no-unwrap");
    assert_eq!(rules[0]["tag"], tag);
    assert_eq!(
        rules[0]["description"],
        "Malformed input must return 400, never panic"
    );
    assert_eq!(rules[0]["enforced_by"], "tests/error_handling.rs");
    assert!(rules[0]["created_at"]
        .as_str()
        .is_some_and(|value| !value.is_empty()));

    let third = project.run(&[
        "log",
        "--tag",
        tag,
        "--summary",
        "Used unwrap() a third time",
        "--source",
        "review",
    ]);
    assert_success(&third);
    assert_eq!(stdout(&third), "");

    let once = project.run(&[
        "log",
        "--tag",
        "docs.missing-changelog",
        "--summary",
        "Forgot the changelog entry",
    ]);
    assert_success(&once);
    assert_eq!(stdout(&once), "");

    let check_covered = project.run(&["check"]);
    assert_eq!(check_covered.status.code(), Some(0));
    assert_eq!(stdout(&check_covered), "");

    let listed = project.run(&["list"]);
    assert_success(&listed);
    let listed_out = stdout(&listed);
    for needle in [
        "rule-no-unwrap",
        tag,
        "tests/error_handling.rs",
        "Malformed input must return 400, never panic",
        "docs.missing-changelog: 1",
    ] {
        assert!(
            listed_out.contains(needle),
            "missing {needle:?} in list output:\n{listed_out}"
        );
    }

    let mistakes_text =
        fs::read_to_string(data_dir.join("mistakes.jsonl")).expect("read mistakes.jsonl");
    let records: Vec<serde_json::Value> = mistakes_text
        .lines()
        .map(|line| serde_json::from_str(line).expect("parse mistakes.jsonl line"))
        .collect();
    assert_eq!(records.len(), 4);
    for record in &records {
        let object = record.as_object().expect("mistake is an object");
        for key in ["id", "timestamp", "tag", "summary", "source"] {
            assert!(object.contains_key(key), "missing field {key}");
        }
        assert!(record["id"].as_str().is_some_and(|value| !value.is_empty()));
        assert!(record["timestamp"]
            .as_str()
            .is_some_and(|value| !value.is_empty()));
    }
    assert_eq!(records[0]["source"], "user-review");
    assert_eq!(records[1]["source"], serde_json::Value::Null);
    assert_eq!(records[0]["tag"], tag);
    assert_eq!(records[1]["tag"], tag);
    assert_eq!(records[2]["tag"], tag);
    assert_eq!(records[3]["tag"], "docs.missing-changelog");
    for (index, record) in records.iter().enumerate() {
        for other in records.iter().skip(index + 1) {
            assert_ne!(record["id"], other["id"]);
        }
    }

    let mut data_entries: Vec<String> = fs::read_dir(&data_dir)
        .expect("read .lintrospect")
        .map(|entry| {
            entry
                .expect("read .lintrospect entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    data_entries.sort();
    assert_eq!(data_entries, ["mistakes.jsonl", "rules.json"]);

    let after = snapshot_outside_data_dir(project.path());
    assert_eq!(before, after, "files outside .lintrospect/ changed");
}
