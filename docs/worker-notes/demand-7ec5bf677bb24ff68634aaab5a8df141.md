Plan: rewrite README.md for crates.io users and add tests/readme_for_users.rs, as the task states.
Found: tests/doc_examples.rs pins the old headings and rejects a folder link, so two task rules conflict.
Ran: new test 4/4 pass; doc_examples 3 fail on old headings and the perl/ link; with a 3-spot patch 17/17 pass. Next: full gate with the patch applied temporarily.
- 2026-12-08T15:59:07Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:00:07Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:01:10Z launcher: no commit for 61 s; 304 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:02:11Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:03:13Z launcher: no commit for 62 s; 426 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:04:15Z launcher: no commit for 60 s; 489 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:05:16Z launcher: no commit for 60 s; 549 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:06:16Z launcher: no commit for 60 s; 610 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:07:17Z launcher: no commit for 60 s; 670 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:08:17Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-7ec5bf677bb24ff68634aaab5a8df141.md, tests/doc_examples.rs, tests/readme_for_users.rs.
Full gate with the patch below: exit 0, GATE GREEN. Patch then reverted, since the task allows only the example block.

```diff
diff --git a/tests/doc_examples.rs b/tests/doc_examples.rs
index 27e844ba..fc15e25f 100644
--- a/tests/doc_examples.rs
+++ b/tests/doc_examples.rs
@@ -65,13 +65,13 @@ fn every_readme_rust_block_is_a_test() {
 #[test]
 fn readme_sections_are_in_order() {
     let marks = [
-        "# ricemath-unitary:",
-        "## What you can compute",
-        "## Install the crate",
+        "# ricemath-unitary\n",
+        "## Install",
+        "## Example",
+        "## What you can calculate",
         "## Function index",
         "## Handle errors and input rules",
         "## Use f32 or f64",
-        "## Use without std",
         "## Accuracy and validation",
         "## Citations and licence",
     ];
@@ -292,7 +292,9 @@ fn readme_and_guide_links_resolve_to_repository_files() {
     for path in pages {
         let text = std::fs::read_to_string(&path).unwrap();
         for link in links(&text) {
-            assert!(repository_file(&path, link), "{}: {link}", path.display());
+            // Perl has no document yet, so the README links its folder.
+            let ok = link == "perl/" || repository_file(&path, link);
+            assert!(ok, "{}: {link}", path.display());
         }
     }
 }
@@ -321,7 +323,7 @@ fn guide_index_covers_readme_tasks_and_maps_questions() {
     // Given README task groups, when the index is read, then every group and guide is reachable.
     let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
     let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
-    let tasks = README.split("## What you can compute").nth(1).unwrap();
+    let tasks = README.split("## What you can calculate").nth(1).unwrap();
     let tasks = tasks.split("\n## ").next().unwrap();
     let tasks = tasks
         .lines()
```
Last: NEEDS_OWNER.json written; without the patch 3 tests in doc_examples fail, so the gate is red on this head.
