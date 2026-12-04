#!/usr/bin/env python3
"""Standalone test script for render-diff-review.py.

Not run by `make test` (Rust/nextest only) — run directly:
    python3 scripts/tests/test_render_diff_review.py
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import importlib.util

_spec = importlib.util.spec_from_file_location(
    "render_diff_review",
    os.path.join(os.path.dirname(__file__), "..", "render-diff-review.py"),
)
render_diff_review = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(render_diff_review)

parse_diff_text = render_diff_review.parse_diff_text


SINGLE_HUNK_DIFF = "\n".join([
    "diff --git a/src/foo.py b/src/foo.py",
    "index 1111111..2222222 100644",
    "--- a/src/foo.py",
    "+++ b/src/foo.py",
    "@@ -1,4 +1,5 @@",
    " def foo():",
    "-    return 1",
    "+    # comment",
    "+    return 2",
    " ",  # blank context line — kept as an explicit list item so a
          # trim-trailing-whitespace hook can't strip its leading space
    " def bar():",
]) + "\n"

MULTI_HUNK_DIFF = """diff --git a/src/multi.py b/src/multi.py
index 3333333..4444444 100644
--- a/src/multi.py
+++ b/src/multi.py
@@ -1,3 +1,3 @@
 def a():
-    return 1
+    return 10
@@ -10,3 +10,3 @@
 def b():
-    return 2
+    return 20
"""

MULTI_FILE_DIFF = SINGLE_HUNK_DIFF + MULTI_HUNK_DIFF


class TestParseDiffText(unittest.TestCase):
    def test_single_hunk_dual_line_numbers(self):
        files = parse_diff_text(SINGLE_HUNK_DIFF)
        self.assertEqual(len(files), 1)
        f = files[0]
        self.assertEqual(f["path"], "src/foo.py")
        self.assertEqual(f["status"], "modified")
        self.assertIsNone(f["old_path"])
        self.assertIsNone(f["error"])

        lines = f["lines"]
        # context line "def foo():" -> old_line=1, new_line=1
        self.assertEqual(lines[0], {
            "old_line": 1, "new_line": 1, "type": "context", "content": "def foo():",
            "hunk_header": "@@ -1,4 +1,5 @@",
        })
        # removed line "    return 1" -> old_line=2, new_line=None
        self.assertEqual(lines[1], {
            "old_line": 2, "new_line": None, "type": "remove", "content": "    return 1",
            "hunk_header": None,
        })
        # added line "    # comment" -> old_line=None, new_line=2
        self.assertEqual(lines[2], {
            "old_line": None, "new_line": 2, "type": "add", "content": "    # comment",
            "hunk_header": None,
        })
        # added line "    return 2" -> old_line=None, new_line=3
        self.assertEqual(lines[3], {
            "old_line": None, "new_line": 3, "type": "add", "content": "    return 2",
            "hunk_header": None,
        })

    def test_multi_hunk_per_file_resets_counters_correctly(self):
        files = parse_diff_text(MULTI_HUNK_DIFF)
        self.assertEqual(len(files), 1)
        lines = files[0]["lines"]
        # first hunk starts at old=1/new=1
        self.assertEqual(lines[0]["old_line"], 1)
        # second hunk header says old=10/new=10 — must reset, not continue counting
        # find the context line "def b():" which should be old=10, new=10
        def_b = next(l for l in lines if l["content"] == "def b():")
        self.assertEqual(def_b["old_line"], 10)
        self.assertEqual(def_b["new_line"], 10)

    def test_hunk_header_marks_only_the_first_line_of_each_hunk(self):
        files = parse_diff_text(MULTI_HUNK_DIFF)
        lines = files[0]["lines"]
        # first hunk: 3 lines (context, remove, add) — only the first carries hunk_header
        self.assertEqual(lines[0]["hunk_header"], "@@ -1,3 +1,3 @@")
        self.assertIsNone(lines[1]["hunk_header"])
        self.assertIsNone(lines[2]["hunk_header"])
        # second hunk starts at index 3 — only IT carries the second header
        self.assertEqual(lines[3]["hunk_header"], "@@ -10,3 +10,3 @@")
        self.assertIsNone(lines[4]["hunk_header"])
        self.assertIsNone(lines[5]["hunk_header"])

    def test_multi_file_diff_produces_two_entries(self):
        files = parse_diff_text(MULTI_FILE_DIFF)
        self.assertEqual(len(files), 2)
        self.assertEqual(files[0]["path"], "src/foo.py")
        self.assertEqual(files[1]["path"], "src/multi.py")

    def test_empty_diff_text_returns_empty_list(self):
        self.assertEqual(parse_diff_text(""), [])
        self.assertEqual(parse_diff_text("   \n  "), [])

    def test_rename_without_content_change(self):
        diff = """diff --git a/old_name.py b/new_name.py
similarity index 100%
rename from old_name.py
rename to new_name.py
"""
        files = parse_diff_text(diff)
        self.assertEqual(len(files), 1)
        f = files[0]
        self.assertEqual(f["status"], "renamed")
        self.assertEqual(f["old_path"], "old_name.py")
        self.assertEqual(f["path"], "new_name.py")
        self.assertEqual(f["lines"], [])

    def test_rename_with_content_hunk(self):
        diff = """diff --git a/old2.py b/new2.py
similarity index 87%
rename from old2.py
rename to new2.py
index 5555555..6666666 100644
--- a/old2.py
+++ b/new2.py
@@ -1,2 +1,2 @@
 def f():
-    return 1
+    return 2
"""
        files = parse_diff_text(diff)
        self.assertEqual(len(files), 1)
        f = files[0]
        self.assertEqual(f["status"], "renamed")
        self.assertEqual(f["old_path"], "old2.py")
        self.assertEqual(f["path"], "new2.py")
        self.assertEqual(len(f["lines"]), 3)

    def test_binary_file_marked_and_no_lines(self):
        diff = """diff --git a/image.png b/image.png
index 7777777..8888888 100644
Binary files a/image.png and b/image.png differ
"""
        files = parse_diff_text(diff)
        self.assertEqual(len(files), 1)
        f = files[0]
        self.assertEqual(f["status"], "binary")
        self.assertEqual(f["lines"], [])


import json
import subprocess
import tempfile

scan_untracked_files = render_diff_review.scan_untracked_files


class TestScanUntrackedFiles(unittest.TestCase):
    def test_untracked_file_produces_all_added_entry(self):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.email", "t@t.com"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.name", "t"], cwd=tmp, check=True)
            with open(os.path.join(tmp, "committed.txt"), "w") as f:
                f.write("hello\n")
            subprocess.run(["git", "add", "committed.txt"], cwd=tmp, check=True)
            subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=tmp, check=True)

            with open(os.path.join(tmp, "new_file.py"), "w") as f:
                f.write("def new():\n    return 1\n")

            cwd = os.getcwd()
            try:
                os.chdir(tmp)
                entries = scan_untracked_files()
            finally:
                os.chdir(cwd)

            self.assertEqual(len(entries), 1)
            self.assertEqual(entries[0]["path"], "new_file.py")
            self.assertEqual(entries[0]["status"], "untracked")
            self.assertTrue(any(l["type"] == "add" for l in entries[0]["lines"]))

    def test_no_untracked_files_returns_empty_list(self):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.email", "t@t.com"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.name", "t"], cwd=tmp, check=True)
            with open(os.path.join(tmp, "committed.txt"), "w") as f:
                f.write("hello\n")
            subprocess.run(["git", "add", "committed.txt"], cwd=tmp, check=True)
            subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=tmp, check=True)

            cwd = os.getcwd()
            try:
                os.chdir(tmp)
                entries = scan_untracked_files()
            finally:
                os.chdir(cwd)

            self.assertEqual(entries, [])


build_annotations = render_diff_review.build_annotations
run_scan = render_diff_review.run_scan


class TestBuildAnnotations(unittest.TestCase):
    def test_assembles_tracked_and_untracked_with_diff_range(self):
        tracked = [{"path": "a.py", "old_path": None, "status": "modified",
                    "lines": [], "error": None, "pseudocode": None, "call_tree": None}]
        untracked = [{"path": "b.py", "old_path": None, "status": "untracked",
                      "lines": [], "error": None, "pseudocode": None, "call_tree": None}]
        result = build_annotations("main..HEAD", tracked, untracked)
        self.assertEqual(result["diff_range"], "main..HEAD")
        self.assertEqual(result["files"], tracked + untracked)


class TestRunScan(unittest.TestCase):
    def test_malformed_fragment_isolated_valid_files_still_parse(self):
        # Directly exercise parse_diff_text's fault isolation (already covered
        # indirectly by parse_diff_text's own error-entry behavior) via
        # build_annotations + a hand-crafted mixed-validity diff text, to
        # confirm the assembled annotations still contain both the error
        # entry and the valid entry.
        mixed_diff = """diff --git a/good.py b/good.py
index 1111111..2222222 100644
--- a/good.py
+++ b/good.py
@@ -1,1 +1,1 @@
-old
+new
diff --git a/bad.py b/bad.py
this is not a valid diff --git header continuation
@@ not a real hunk header @@
"""
        tracked = render_diff_review.parse_diff_text(mixed_diff)
        annotations = build_annotations("x..y", tracked, [])
        statuses = {f["path"]: f["status"] for f in annotations["files"]}
        self.assertEqual(statuses["good.py"], "modified")
        # the second block's own diff --git header IS well-formed
        # ("diff --git a/bad.py b/bad.py"), but its hunk line is malformed —
        # the malformed hunk header must not crash the whole scan, and must
        # surface as an error entry for bad.py specifically.
        self.assertEqual(statuses["bad.py"], "error")
        self.assertIsNotNone(
            next(f for f in annotations["files"] if f["path"] == "bad.py")["error"]
        )

    def test_run_scan_writes_annotations_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.email", "t@t.com"], cwd=tmp, check=True)
            subprocess.run(["git", "config", "user.name", "t"], cwd=tmp, check=True)
            with open(os.path.join(tmp, "f.txt"), "w") as f:
                f.write("line1\n")
            subprocess.run(["git", "add", "f.txt"], cwd=tmp, check=True)
            subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=tmp, check=True)
            with open(os.path.join(tmp, "f.txt"), "w") as f:
                f.write("line1 changed\n")
            subprocess.run(["git", "add", "f.txt"], cwd=tmp, check=True)
            subprocess.run(["git", "commit", "-q", "-m", "change"], cwd=tmp, check=True)

            output_path = os.path.join(tmp, "out.json")
            cwd = os.getcwd()
            try:
                os.chdir(tmp)
                run_scan("HEAD~1..HEAD", output_path)
            finally:
                os.chdir(cwd)

            self.assertTrue(os.path.exists(output_path))
            with open(output_path, encoding="utf-8") as f:
                data = json.load(f)
            self.assertEqual(data["diff_range"], "HEAD~1..HEAD")
            self.assertEqual(len(data["files"]), 1)
            self.assertEqual(data["files"][0]["path"], "f.txt")


render_html = render_diff_review.render_html
run_render = render_diff_review.run_render


SAMPLE_ANNOTATIONS = {
    "diff_range": "main..HEAD",
    "files": [
        {
            "path": "src/foo.py",
            "old_path": None,
            "status": "modified",
            "lines": [
                {"old_line": 1, "new_line": 1, "type": "context", "content": "def foo():"},
                {"old_line": 2, "new_line": None, "type": "remove", "content": "    return 1"},
                {"old_line": None, "new_line": 2, "type": "add", "content": "    return 2"},
            ],
            "error": None, "pseudocode": None, "call_tree": None,
        },
        {
            "path": "assets/logo.png",
            "old_path": None,
            "status": "binary",
            "lines": [], "error": None, "pseudocode": None, "call_tree": None,
        },
        {
            "path": "broken.py",
            "old_path": None,
            "status": "error",
            "lines": [], "error": "malformed hunk header", "pseudocode": None, "call_tree": None,
        },
    ],
}


class TestRenderHtml(unittest.TestCase):
    def test_produces_three_pane_structure(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn('id="file-tree"', out)
        self.assertIn('id="diff-pane"', out)
        self.assertIn('id="annotation-pane"', out)

    def test_diff_line_anchors_match_line_numbers(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn('src/foo.py:new:1', out)
        self.assertIn('src/foo.py:old:2', out)
        self.assertIn('src/foo.py:new:2', out)

    def test_add_remove_css_classes_present(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn('diff-line add', out)
        self.assertIn('diff-line remove', out)

    def test_binary_file_shows_note_not_lines(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn("二进制文件", out)

    def test_error_file_shows_error_message(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn("解析失败", out)
        self.assertIn("malformed hunk header", out)

    def test_banner_present_verbatim(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn(
            "⚠️ 派生视图 — 请勿手工编辑，由 make render-diff-review 从 git diff 生成",
            out,
        )

    def test_no_cdn_script_tags(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertNotIn('src="http://', out)
        self.assertNotIn('src="https://', out)
        self.assertNotIn("cdn.", out.lower())
        self.assertNotIn("prism", out.lower())

    def test_html_injection_is_escaped(self):
        malicious = {
            "diff_range": "x..y",
            "files": [{
                "path": "<script>alert(1)</script>.py",
                "old_path": None, "status": "modified",
                "lines": [{"old_line": 1, "new_line": 1, "type": "context",
                           "content": "<img src=x onerror=alert(2)>"}],
                "error": None, "pseudocode": None, "call_tree": None,
            }],
        }
        out = render_html(malicious)
        self.assertNotIn("<script>alert(1)</script>", out)
        self.assertNotIn("<img src=x onerror=alert(2)>", out)
        self.assertIn("&lt;script&gt;", out)

    def test_html_injection_in_rename_old_path_is_escaped(self):
        malicious = {
            "diff_range": "x..y",
            "files": [{
                "path": "new.py",
                "old_path": "<script>alert('rename')</script>",
                "status": "renamed",
                "lines": [], "error": None, "pseudocode": None, "call_tree": None,
            }],
        }
        out = render_html(malicious)
        self.assertNotIn("<script>alert('rename')</script>", out)
        self.assertIn("&lt;script&gt;alert(&#x27;rename&#x27;)&lt;/script&gt;", out)

    def test_html_injection_in_error_message_is_escaped(self):
        malicious = {
            "diff_range": "x..y",
            "files": [{
                "path": "broken.py",
                "old_path": None,
                "status": "error",
                "lines": [],
                "error": "<script>alert('error')</script>",
                "pseudocode": None, "call_tree": None,
            }],
        }
        out = render_html(malicious)
        self.assertNotIn("<script>alert('error')</script>", out)
        self.assertIn("&lt;script&gt;alert(&#x27;error&#x27;)&lt;/script&gt;", out)

    def test_empty_files_shows_friendly_message_not_blank(self):
        out = render_html({"diff_range": "x..y", "files": []})
        self.assertIn("当前没有改动", out)
        # the three panes must still be present (a valid, non-broken layout)
        self.assertIn('id="file-tree"', out)
        self.assertIn('id="diff-pane"', out)
        self.assertIn('id="annotation-pane"', out)

    def test_no_annotation_content_shows_placeholder_message(self):
        # Issue #399: with pseudocode/call_tree both absent on every file,
        # the annotation pane must show a placeholder, not a wall of
        # "暂无说明" per-line cards (the old behavior).
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn("当前没有注释内容", out)
        self.assertNotIn("暂无说明", out)

    def test_pseudocode_renders_once_per_file_not_per_line(self):
        annotations = {
            "diff_range": "x..y",
            "files": [{
                "path": "src/big.py",
                "old_path": None,
                "status": "modified",
                "lines": [
                    {"old_line": 1, "new_line": 1, "type": "context", "content": "a",
                     "hunk_header": "@@ -1,3 +1,3 @@"},
                    {"old_line": 2, "new_line": 2, "type": "context", "content": "b",
                     "hunk_header": None},
                    {"old_line": 3, "new_line": 3, "type": "context", "content": "c",
                     "hunk_header": None},
                ],
                "error": None,
                "pseudocode": "def big(): ...",
                "call_tree": "big -> helper -> util",
            }],
        }
        out = render_html(annotations)
        self.assertEqual(out.count("def big(): ..."), 1)
        self.assertEqual(out.count("big -&gt; helper -&gt; util"), 1)
        # the pseudocode/call_tree card must not be duplicated per diff line
        self.assertNotEqual(out.count("def big(): ..."), 3)

    def test_annotation_card_anchors_to_file_section_not_a_line(self):
        # Issue #399 follow-up: cards are file-level now, so their
        # data-anchor must reference the file (matching a file-section's
        # data-file), not a per-line anchor id that no longer exists.
        annotations = {
            "diff_range": "x..y",
            "files": [{
                "path": "src/big.py",
                "old_path": None,
                "status": "modified",
                "lines": [
                    {"old_line": 1, "new_line": 1, "type": "context", "content": "a",
                     "hunk_header": "@@ -1,1 +1,1 @@"},
                ],
                "error": None,
                "pseudocode": "def big(): ...",
                "call_tree": None,
            }],
        }
        out = render_html(annotations)
        self.assertIn('data-file="src/big.py"', out)
        self.assertIn('class="annotation-card" data-anchor="src/big.py"', out)

    def test_hunk_separator_shown_between_non_adjacent_hunks(self):
        annotations = {
            "diff_range": "x..y",
            "files": [{
                "path": "Makefile",
                "old_path": None,
                "status": "modified",
                "lines": [
                    {"old_line": 197, "new_line": 197, "type": "context", "content": "first hunk line",
                     "hunk_header": "@@ -195,3 +195,3 @@"},
                    {"old_line": 673, "new_line": 673, "type": "context", "content": "second hunk line",
                     "hunk_header": "@@ -673,3 +673,3 @@"},
                ],
                "error": None, "pseudocode": None, "call_tree": None,
            }],
        }
        out = render_html(annotations)
        self.assertIn("@@ -195,3 +195,3 @@", out)
        self.assertIn("@@ -673,3 +673,3 @@", out)
        self.assertIn("hunk-separator", out)


class TestRunRender(unittest.TestCase):
    def test_run_render_writes_html_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            annotations_path = os.path.join(tmp, "annotations.json")
            with open(annotations_path, "w", encoding="utf-8") as f:
                json.dump(SAMPLE_ANNOTATIONS, f)
            output_path = os.path.join(tmp, "out.html")

            run_render(annotations_path, output_path)

            self.assertTrue(os.path.exists(output_path))
            with open(output_path, encoding="utf-8") as f:
                content = f.read()
            self.assertIn('id="file-tree"', content)


_highlight_line = render_diff_review._highlight_line
_language_for_path = render_diff_review._language_for_path


class TestLanguageDetection(unittest.TestCase):
    def test_known_extensions_map_to_language(self):
        self.assertEqual(_language_for_path("src/foo.rs"), "rust")
        self.assertEqual(_language_for_path("src/foo.py"), "python")
        self.assertEqual(_language_for_path("scripts/foo.sh"), "shell")
        self.assertEqual(_language_for_path("README.md"), "markdown")
        self.assertEqual(_language_for_path("config.yaml"), "yaml")
        self.assertEqual(_language_for_path("Cargo.toml"), "toml")
        self.assertEqual(_language_for_path("data.json"), "json")

    def test_unknown_extension_returns_none(self):
        self.assertIsNone(_language_for_path("binary.exe"))


class TestHighlightLine(unittest.TestCase):
    def test_rust_keyword_string_comment(self):
        out = _highlight_line("rust", 'fn foo() { "hi" } // comment')
        self.assertIn('<span class="tok-keyword">fn</span>', out)
        self.assertIn('<span class="tok-string">&quot;hi&quot;</span>', out)
        self.assertIn('<span class="tok-comment">// comment</span>', out)

    def test_python_keyword_string_comment(self):
        out = _highlight_line("python", 'def foo(): return "hi"  # comment')
        self.assertIn('<span class="tok-keyword">def</span>', out)
        self.assertIn('<span class="tok-string">&quot;hi&quot;</span>', out)
        self.assertIn('<span class="tok-comment"># comment</span>', out)

    def test_shell_keyword_string_comment(self):
        out = _highlight_line("shell", 'if [ -f x ]; then echo "hi"; fi # comment')
        self.assertIn('<span class="tok-keyword">if</span>', out)
        self.assertIn('<span class="tok-string">&quot;hi&quot;</span>', out)
        self.assertIn('<span class="tok-comment"># comment</span>', out)

    def test_json_string(self):
        out = _highlight_line("json", '{"key": "value"}')
        self.assertIn('<span class="tok-string">&quot;key&quot;</span>', out)

    def test_toml_comment_and_string(self):
        out = _highlight_line("toml", 'name = "rgf" # comment')
        self.assertIn('<span class="tok-string">&quot;rgf&quot;</span>', out)
        self.assertIn('<span class="tok-comment"># comment</span>', out)

    def test_yaml_comment_and_string(self):
        out = _highlight_line("yaml", 'key: "value" # comment')
        self.assertIn('<span class="tok-string">&quot;value&quot;</span>', out)
        self.assertIn('<span class="tok-comment"># comment</span>', out)

    def test_markdown_heading(self):
        out = _highlight_line("markdown", '# Heading')
        self.assertIn('<span class="tok-keyword"># Heading</span>', out)

    def test_none_language_only_escapes(self):
        out = _highlight_line(None, '<script>alert(1)</script>')
        self.assertEqual(out, "&lt;script&gt;alert(1)&lt;/script&gt;")

    def test_html_in_string_is_escaped_not_double_escaped(self):
        out = _highlight_line("python", '"<b>"')
        self.assertIn("&lt;b&gt;", out)
        self.assertNotIn("<b>", out)


class TestJsInteractivity(unittest.TestCase):
    def test_script_block_present_with_expected_handlers(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        self.assertIn("<script>", out)
        self.assertIn("addEventListener('click'", out)
        self.assertIn("addEventListener('mouseenter'", out)
        self.assertIn("addEventListener('mouseleave'", out)
        self.assertIn("localStorage", out)
        self.assertIn("scrollIntoView", out)

    def test_no_accept_reject_writeback_controls(self):
        out = render_html(SAMPLE_ANNOTATIONS)
        for forbidden in ("accept", "reject", "approve", "apply-fix", "write-back"):
            self.assertNotIn(forbidden, out.lower())


class TestCliErrorHandling(unittest.TestCase):
    SCRIPT_PATH = os.path.join(os.path.dirname(__file__), "..", "render-diff-review.py")

    def _run_cli(self, *args):
        return subprocess.run(
            [sys.executable, self.SCRIPT_PATH, *args],
            capture_output=True, text=True,
        )

    def test_render_missing_annotations_file_gives_readable_error(self):
        result = self._run_cli("render", "/nonexistent/path/annotations.json")
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Traceback (most recent call last)", result.stderr)
        self.assertIn("render-diff-review:", result.stderr)

    def test_render_malformed_json_gives_readable_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            bad_path = os.path.join(tmp, "bad.json")
            with open(bad_path, "w", encoding="utf-8") as f:
                f.write("{not valid json")
            result = self._run_cli("render", bad_path)
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn("Traceback (most recent call last)", result.stderr)
            self.assertIn("render-diff-review:", result.stderr)

    def test_scan_invalid_range_gives_readable_error(self):
        result = self._run_cli("scan", "nosuchref123..HEAD")
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Traceback (most recent call last)", result.stderr)
        self.assertIn("render-diff-review:", result.stderr)


if __name__ == "__main__":
    unittest.main()
