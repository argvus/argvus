use std::fs;
use std::os::unix::fs::symlink;

use super::*;

fn context<'a>(
  root: &'a Path,
  build: bool,
  reads: &'a mut HashMap<PathBuf, String>,
  canceled: &'a AtomicBool,
) -> ToolContext<'a> {
  ToolContext {
    root,
    project: root,
    build,
    permission: Permission::Ask,
    reads,
    ro_binds: &[],
    canceled,
  }
}

/// Run `name` in Build with `arguments`, as the agent does: prepare, then
/// run.
fn call(
  root: &Path,
  reads: &mut HashMap<PathBuf, String>,
  name: &str,
  arguments: Value,
) -> io::Result<String> {
  let canceled = AtomicBool::new(false);
  let tool = find(name).unwrap();
  tool.validate(&arguments).map_err(io::Error::other)?;
  let mut context = context(root, true, reads, &canceled);
  tool.prepare(&arguments, &mut context)?;
  tool.run(&arguments, &mut context)
}

#[test]
fn plan_gets_the_reading_tools_and_schemas_list_every_field() {
  let names = |build| {
    declarations(build)
      .as_array()
      .unwrap()
      .iter()
      .map(|tool| tool["function"]["name"].as_str().unwrap().to_owned())
      .collect::<Vec<_>>()
  };
  assert_eq!(names(false), ["read", "grep", "glob", "list"]);
  assert_eq!(
    names(true),
    [
      "read", "grep", "glob", "list", "edit", "write", "delete", "shell"
    ]
  );
  let schema = action_schema(&declarations(true));
  let fields = schema["properties"]["arguments"]["properties"]
    .as_object()
    .unwrap();
  for field in [
    "path",
    "offset",
    "limit",
    "pattern",
    "glob",
    "case_insensitive",
    "depth",
    "old_string",
    "new_string",
    "replace_all",
    "content",
    "command",
    "network",
    "unrestricted",
  ] {
    assert!(fields.contains_key(field), "{field}");
  }
  assert_eq!(
    signatures(false),
    "read(path, limit?, offset?), grep(pattern, case_insensitive?, glob?, path?), glob(pattern), list(path, depth?)"
  );
  assert!(signatures(true).ends_with("shell(command, network?, unrestricted?)"));
  // Short descriptions keep the request small for local models.
  for tool in TOOLS
    .iter()
    .chain([&delegate::Delegate as &dyn Tool].iter())
  {
    assert!(tool.description().len() <= 140, "{}", tool.name());
  }
}

#[test]
fn toolsets_follow_the_agent_and_name_the_agents_to_delegate_to() {
  let agents = vec![("explorer".to_owned(), "Finds code".to_owned())];
  let reader = Toolset::new(
    true,
    |tool| matches!(tool, "read" | "grep"),
    agents.clone(),
    &[],
  );
  assert_eq!(reader.names(), ["read", "grep"]);
  assert!(reader.find("shell").is_none() && reader.agents().is_empty());
  let planner = Toolset::new(false, |_| true, agents, &[]);
  assert_eq!(
    planner.names(),
    ["read", "grep", "glob", "list", "delegate"]
  );
  let declarations = planner.declarations();
  let agent = &declarations[4]["function"]["parameters"]["properties"]["agent"];
  assert_eq!(agent["enum"], json!(["explorer"]));
  assert_eq!(agent["description"], "Agent to run: explorer (Finds code)");
  assert!(
    planner
      .signatures()
      .ends_with("delegate(agent, task). Agents: explorer")
  );
  // Without agents there is nothing to delegate to.
  assert!(
    Toolset::new(true, |_| true, Vec::new(), &[])
      .find("delegate")
      .is_none()
  );
}

#[test]
fn arguments_are_checked_and_numbers_may_arrive_as_text() {
  let read = find("read").unwrap();
  assert!(read.validate(&json!({"path": "a"})).is_ok());
  assert!(read.validate(&json!({"path": "a", "offset": "10"})).is_ok());
  assert!(
    read
      .validate(&json!({"path": "a", "offset": "ten"}))
      .is_err()
  );
  assert!(
    read
      .validate(&json!({"path": "a", "tool": "read"}))
      .is_err()
  );
  assert!(read.validate(&json!({"path": 1})).is_err());
  assert!(find("search").is_none());
  assert!(
    find("grep")
      .unwrap()
      .validate(&json!({"pattern": "("}))
      .is_err()
  );
  assert!(
    find("list")
      .unwrap()
      .validate(&json!({"path": ".", "depth": 4}))
      .is_err()
  );
  let shell = find("shell").unwrap();
  assert_eq!(shell.access(&json!({"command": "ls"})), Access::Execute);
  assert_eq!(
    shell.access(&json!({"command": "ls", "network": "true"})),
    Access::Network
  );
  assert_eq!(
    shell.access(&json!({"command": "ls", "network": true, "unrestricted": true})),
    Access::Unrestricted
  );
}

#[test]
fn reads_are_paged_and_recorded_whole() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  let content: String = (1..=500).map(|line| format!("row {line}\n")).collect();
  fs::write(root.join("big.txt"), &content).unwrap();
  let mut reads = HashMap::new();
  let first = call(root, &mut reads, "read", json!({"path": "./big.txt"})).unwrap();
  assert!(first.starts_with("   1│ row 1\n"));
  assert!(first.ends_with(" 400│ row 400\n[lines 1-400 of 500]"));
  assert_eq!(reads[Path::new("big.txt")], content);
  let rest = call(
    root,
    &mut reads,
    "read",
    json!({"path": "big.txt", "offset": 451, "limit": "100"}),
  )
  .unwrap();
  assert!(rest.starts_with(" 451│ row 451\n"));
  assert!(rest.ends_with("[lines 451-500 of 500]"));
}

#[test]
fn edits_replace_one_exact_match_of_a_file_that_was_read() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  fs::write(root.join("a.rs"), "let threads = 4;\nlet batch = 4;\n").unwrap();
  let mut reads = HashMap::new();
  let edit = |old: &str, new: &str| json!({"path": "a.rs", "old_string": old, "new_string": new});
  // Without a read first.
  let error = call(root, &mut reads, "edit", edit("threads = 4", "threads = 8")).unwrap_err();
  assert!(error.to_string().contains("Read the file"), "{error}");
  call(root, &mut reads, "read", json!({"path": "a.rs"})).unwrap();
  // Not found and ambiguous.
  let error = call(root, &mut reads, "edit", edit("threads = 5", "x")).unwrap_err();
  assert!(error.to_string().contains("not found"), "{error}");
  let error = call(root, &mut reads, "edit", edit("= 4", "= 8")).unwrap_err();
  assert!(error.to_string().contains("appears 2 times"), "{error}");
  assert_eq!(
    fs::read_to_string(root.join("a.rs")).unwrap(),
    "let threads = 4;\nlet batch = 4;\n"
  );
  // One match: the result is the diff the approval showed.
  let canceled = AtomicBool::new(false);
  let arguments = edit("threads = 4", "threads = 8");
  let tool = find("edit").unwrap();
  let mut build = context(root, true, &mut reads, &canceled);
  let prepared = tool.prepare(&arguments, &mut build).unwrap();
  let diff = prepared.preview.unwrap();
  assert!(
    diff.contains("-let threads = 4;\n+let threads = 8;\n"),
    "{diff}"
  );
  let report = tool.run(&arguments, &mut build).unwrap();
  assert_eq!(report, format!("Edited a.rs\n{diff}"));
  assert_eq!(
    fs::read_to_string(root.join("a.rs")).unwrap(),
    "let threads = 8;\nlet batch = 4;\n"
  );
  // The edit is the new reference, so a second edit needs no new read.
  let mut all = edit("= ", "= 1");
  all["replace_all"] = json!(true);
  call(root, &mut reads, "edit", all).unwrap();
  assert_eq!(
    fs::read_to_string(root.join("a.rs")).unwrap(),
    "let threads = 18;\nlet batch = 14;\n"
  );
}

#[test]
fn edits_refuse_a_file_changed_outside_and_plan_mode() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  fs::write(root.join("a.txt"), "alpha\n").unwrap();
  let mut reads = HashMap::new();
  call(root, &mut reads, "read", json!({"path": "a.txt"})).unwrap();
  fs::write(root.join("a.txt"), "alpha beta\n").unwrap();
  let arguments = json!({"path": "a.txt", "old_string": "alpha", "new_string": "gamma"});
  let error = call(root, &mut reads, "edit", arguments.clone()).unwrap_err();
  assert!(
    error.to_string().contains("changed since it was read"),
    "{error}"
  );
  assert_eq!(
    fs::read_to_string(root.join("a.txt")).unwrap(),
    "alpha beta\n"
  );
  // The change between approval and run is refused too.
  call(root, &mut reads, "read", json!({"path": "a.txt"})).unwrap();
  let canceled = AtomicBool::new(false);
  let tool = find("edit").unwrap();
  let mut build = context(root, true, &mut reads, &canceled);
  tool.prepare(&arguments, &mut build).unwrap();
  fs::write(root.join("a.txt"), "alpha again\n").unwrap();
  assert!(tool.run(&arguments, &mut build).is_err());
  assert!(
    tool
      .run(&arguments, &mut context(root, false, &mut reads, &canceled))
      .is_err()
  );
  assert_eq!(
    fs::read_to_string(root.join("a.txt")).unwrap(),
    "alpha again\n"
  );
}

#[test]
fn writes_create_directories_but_never_follow_links_or_enter_git() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  let mut reads = HashMap::new();
  let write = |path: &str| json!({"path": path, "content": "hello\n"});
  let report = call(root, &mut reads, "write", write("src/deep/new.rs")).unwrap();
  assert_eq!(report, "Created src/deep/new.rs (1 lines)");
  assert_eq!(
    fs::read_to_string(root.join("src/deep/new.rs")).unwrap(),
    "hello\n"
  );
  // An existing file that was not read is refused.
  call(root, &mut reads, "write", write("exists")).unwrap();
  let mut fresh = HashMap::new();
  let error = call(root, &mut fresh, "write", write("exists")).unwrap_err();
  assert!(error.to_string().contains("The file exists"), "{error}");
  // A link on the way is not followed, even to create a directory below it.
  let outside = tempfile::tempdir().unwrap();
  symlink(outside.path(), root.join("link")).unwrap();
  assert!(call(root, &mut reads, "write", write("link/escape.txt")).is_err());
  assert!(call(root, &mut reads, "write", write("link/sub/escape.txt")).is_err());
  assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
  // .git is reserved at any depth.
  for path in [".git/config", "sub/.git/hooks/post-commit", ".git"] {
    assert!(
      call(root, &mut reads, "write", write(path)).is_err(),
      "{path}"
    );
  }
  assert!(!root.join(".git").exists());
  assert!(!root.join("sub/.git").exists());
}

#[test]
fn rewriting_a_read_file_reports_a_diff_and_keeps_external_changes() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  let canceled = AtomicBool::new(false);
  let mut reads = HashMap::new();
  let write = find("write").unwrap();
  let arguments = json!({"path": "file", "content": "hello\n"});
  assert!(
    write
      .run(&arguments, &mut context(root, false, &mut reads, &canceled))
      .is_err()
  );
  assert!(!root.join("file").exists());
  call(root, &mut reads, "write", arguments.clone()).unwrap();
  let rewrite = json!({"path": "file", "content": "bye\n"});
  let report = call(root, &mut reads, "write", rewrite.clone()).unwrap();
  assert!(report.starts_with("Wrote file\n--- a/file\n+++ b/file\n"));
  assert!(report.ends_with("-hello\n+bye\n"));
  fs::write(root.join("file"), "external\n").unwrap();
  let mut build = context(root, true, &mut reads, &canceled);
  assert!(write.prepare(&rewrite, &mut build).unwrap().changed);
  assert_eq!(build.reads[Path::new("file")], "external\n");
  fs::write(root.join("file"), "external again\n").unwrap();
  assert!(write.run(&rewrite, &mut build).is_err());
  assert_eq!(
    fs::read_to_string(root.join("file")).unwrap(),
    "external again\n"
  );
  assert!(directory(root, Path::new("..")).is_err());
  assert!(directory(root, Path::new(".git")).is_err());
}

#[test]
fn deletion_checks_mode_and_approved_contents() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  let target = root.join("sample");
  fs::write(&target, "original").unwrap();
  let canceled = AtomicBool::new(false);
  let mut reads = HashMap::from([(PathBuf::from("sample"), String::from("original"))]);
  let delete = find("delete").unwrap();
  let arguments = json!({"path": "sample"});
  assert!(
    delete
      .run(&arguments, &mut context(root, false, &mut reads, &canceled))
      .is_err()
  );
  fs::write(&target, "updated").unwrap();
  assert!(
    delete
      .run(&arguments, &mut context(root, true, &mut reads, &canceled))
      .is_err()
  );
  assert_eq!(fs::read_to_string(&target).unwrap(), "updated");
  let mut approval = context(root, true, &mut reads, &canceled);
  delete.prepare(&arguments, &mut approval).unwrap();
  delete.run(&arguments, &mut approval).unwrap();
  assert!(!target.exists());
}

/// A project with an ignored directory, a binary file, a `.git`
/// directory and a link to a directory outside it.
fn sample_project() -> (tempfile::TempDir, tempfile::TempDir) {
  let project = tempfile::tempdir().unwrap();
  let outside = tempfile::tempdir().unwrap();
  let root = project.path();
  fs::create_dir_all(root.join("src/agent")).unwrap();
  fs::create_dir_all(root.join("build")).unwrap();
  fs::create_dir_all(root.join(".git")).unwrap();
  fs::create_dir_all(root.join("target/debug")).unwrap();
  fs::write(root.join(".gitignore"), "build/\n*.log\n").unwrap();
  fs::write(
    root.join("src/main.rs"),
    "fn main() {\n  let threads = 4;\n}\n",
  )
  .unwrap();
  fs::write(
    root.join("src/agent/mod.rs"),
    "// THREADS are counted here\n",
  )
  .unwrap();
  fs::write(root.join("build/out.rs"), "let threads = 4;\n").unwrap();
  fs::write(root.join("run.log"), "threads = 4\n").unwrap();
  fs::write(root.join(".git/config"), "threads = 4\n").unwrap();
  fs::write(root.join("target/debug/x.rs"), "fn x() {}\n").unwrap();
  fs::write(root.join("blob.bin"), b"threads\0\x01\x02").unwrap();
  fs::write(outside.path().join("secret.rs"), "let threads = 4;\n").unwrap();
  symlink(outside.path(), root.join("outside")).unwrap();
  (project, outside)
}

#[test]
fn grep_respects_gitignore_and_skips_binaries_links_and_git() {
  let (project, _outside) = sample_project();
  let root = project.path();
  let mut reads = HashMap::new();
  let grep = |reads: &mut HashMap<PathBuf, String>, arguments: Value| {
    call(root, reads, "grep", arguments).unwrap()
  };
  // Indentation is kept, so the model can copy it into an edit.
  assert_eq!(
    grep(&mut reads, json!({"pattern": "threads = \\d"})),
    "src/main.rs:2:   let threads = 4;"
  );
  assert_eq!(
    grep(
      &mut reads,
      json!({"pattern": "threads", "case_insensitive": "true", "path": "src"})
    ),
    "src/agent/mod.rs:1: // THREADS are counted here\nsrc/main.rs:2:   let threads = 4;"
  );
  assert_eq!(
    grep(
      &mut reads,
      json!({"pattern": "threads", "glob": "mod.rs", "case_insensitive": true})
    ),
    "src/agent/mod.rs:1: // THREADS are counted here"
  );
  assert_eq!(
    grep(&mut reads, json!({"pattern": "fn", "path": "src/main.rs"})),
    "src/main.rs:1: fn main() {"
  );
  assert_eq!(
    grep(&mut reads, json!({"pattern": "nothing here"})),
    "No matches"
  );
  assert!(
    call(
      root,
      &mut reads,
      "grep",
      json!({"pattern": "x", "path": "outside"})
    )
    .is_err()
  );
  assert!(
    call(
      root,
      &mut reads,
      "grep",
      json!({"pattern": "x", "path": "../"})
    )
    .is_err()
  );
}

#[test]
fn grep_stops_at_its_limit() {
  let project = tempfile::tempdir().unwrap();
  let root = project.path();
  fs::write(root.join("many.txt"), "hit\n".repeat(250)).unwrap();
  let output = call(root, &mut HashMap::new(), "grep", json!({"pattern": "hit"})).unwrap();
  assert_eq!(output.lines().count(), 201);
  assert!(output.ends_with("narrow the pattern, path or glob]"));
}

#[test]
fn glob_and_list_show_the_project_without_ignored_or_linked_entries() {
  let (project, _outside) = sample_project();
  let root = project.path();
  let mut reads = HashMap::new();
  assert_eq!(
    call(root, &mut reads, "glob", json!({"pattern": "**/*.rs"})).unwrap(),
    "src/agent/mod.rs\nsrc/main.rs"
  );
  assert_eq!(
    call(root, &mut reads, "glob", json!({"pattern": "./src/*.rs"})).unwrap(),
    "src/main.rs"
  );
  assert_eq!(
    call(root, &mut reads, "glob", json!({"pattern": "*.md"})).unwrap(),
    "No files match"
  );
  assert_eq!(
    call(root, &mut reads, "list", json!({"path": "."})).unwrap(),
    ".gitignore\nblob.bin\nbuild/\n  out.rs\noutside@\nrun.log\nsrc/\n  agent/\n  main.rs"
  );
  assert_eq!(
    call(root, &mut reads, "list", json!({"path": "src", "depth": 3})).unwrap(),
    "agent/\n  mod.rs\nmain.rs"
  );
  assert!(call(root, &mut reads, "list", json!({"path": "outside"})).is_err());
  assert!(call(root, &mut reads, "list", json!({"path": ".git"})).is_err());
}

#[test]
fn long_results_are_cut_with_a_note() {
  assert_eq!(bounded("short".into()), "short");
  let long = "é".repeat(OUTPUT_LIMIT);
  let cut = bounded(long.clone());
  assert!(cut.len() < long.len());
  let kept = cut.split("\n[truncated: ").next().unwrap();
  assert!(kept.len() <= OUTPUT_LIMIT);
  assert!(cut.ends_with(&format!("[truncated: {} bytes]", long.len() - kept.len())));
}
