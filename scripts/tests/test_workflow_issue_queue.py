"""Exercise the shipped scheduler with fixture tracker data and real workflow contracts."""
import concurrent.futures
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("queue_driver", ROOT / "skills/rgf-workflow/scripts/issue_queue.py")
driver = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(driver)


class QueueTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.bin = Path(os.environ.get("GF_BIN") or shutil.which("rgf") or ROOT / "target/debug/rgf").resolve()
        env = patch.dict(os.environ, {"PATH": str(self.bin.parent) + os.pathsep + os.environ["PATH"]})
        env.start()
        self.addCleanup(env.stop)
        self.tracker = {}
        fetch = patch.object(driver, "view", side_effect=lambda root, n: self.tracker[n])
        self.fetch = fetch.start()
        self.addCleanup(fetch.stop)

    def issue(self, n, rank=2, requires="", state="open"):
        self.tracker[n] = dict(number=n, title=f"[P{rank}] fix", url=f"https://example.org/r/issues/{n}",
                               state=state, body=requires, labels=[])

    def call(self, action, **values):
        return driver.dispatch(self.root, SimpleNamespace(action=action, **values))

    def claim(self, q, n):
        return self.call("claim", queue=q, issue=n, mode="fast", skill_source="inline")

    def test_dependency_order_independent_progress_and_resume(self):
        self.issue(3, 1, "Blocked by: #9")
        self.issue(9, 3)
        self.issue(1, 2)
        plan = self.call("start", issues=[3, 1, 9, 3])
        q = plan["queue"]
        self.assertEqual(plan["next"], 9)
        owned = self.claim(q, 9)
        cid = owned["issues"][2]["contract"]
        with self.assertRaises(ValueError):
            self.claim(q, 1)
        self.call("checkpoint", queue=q, issue=9, contract=cid, note="confirm test result")
        restarted = self.call("start", issues=[9, 3, 1])
        self.assertEqual((restarted["queue"], restarted["next"]), (q, 9))
        self.assertEqual(restarted["issues"][2]["checkpoint"], "confirm test result")
        file = self.root / f".cache/workflows/active/{cid}.json"
        contract = json.loads(file.read_text())
        self.assertEqual(contract["phases"]["1"]["evidence"]["issue_url"], self.tracker[9]["url"])
        contract["current_phase"] = 4
        contract["phases"]["4"]["status"] = "complete"
        file.write_text(json.dumps(contract))
        driver.run([str(self.bin), "workflow", "archive", cid], self.root)
        waiting = self.call("resume", queue=q)
        self.assertEqual(waiting["next"], 1)
        self.assertEqual(waiting["issues"][2]["status"], "awaiting_closure")
        self.tracker[9]["state"] = "closed"
        self.assertEqual(self.call("resume", queue=q)["next"], 3)
        other = self.claim(q, 3)["issues"][1]["contract"]
        self.assertNotEqual(other, cid)

    def test_new_dependency_pauses_active_issue_and_resumes_its_contract(self):
        self.issue(1, 1)
        self.issue(2, 3)
        self.issue(3, 2)
        q = self.call("start", issues=[1, 2, 3])["queue"]
        original = self.claim(q, 1)["issues"][0]["contract"]
        self.tracker[1]["body"] = "Blocked by: #2"
        self.assertEqual(self.call("resume", queue=q)["next"], 2)
        self.assertEqual(self.claim(q, 2)["next"], 2)
        self.tracker[2]["state"] = "closed"
        plan = self.call("resume", queue=q)
        self.assertEqual(plan["next"], 2)  # Finish local delivery first.
        self.assertEqual(plan["issues"][0]["contract"], original)

    def test_closed_external_dependencies_and_unavailable_reference(self):
        self.issue(7, 1, "Blocked by: #90, #91")
        self.issue(90)
        self.issue(91, state="closed")
        self.issue(5)
        plan = self.call("start", issues=[5, 7])
        self.assertEqual(plan["next"], 5)
        self.assertEqual(plan["issues"][1]["blockers"], [90])
        self.assertEqual(len(plan["issues"]), 2)
        self.tracker[90]["state"] = "closed"
        self.assertEqual(self.call("resume", queue=plan["queue"])["next"], 7)
        del self.tracker[91]
        with self.assertRaises(KeyError):
            self.claim(plan["queue"], 7)
        self.assertFalse((self.root / ".cache/workflows/active").exists())

    def test_cycle_and_priority(self):
        self.issue(1, 3, "Blocked by: #2")
        self.issue(2, 2, "Blocked by: #1")
        with self.assertRaisesRegex(ValueError, "cycle"):
            self.call("start", issues=[1, 2])
        self.tracker[1]["body"] = self.tracker[2]["body"] = ""
        self.tracker[1]["labels"] = [{"name": "priority:high"}]
        self.assertEqual(self.call("start", issues=[1, 2])["next"], 1)

    def test_duplicate_claim_and_recovery_after_lost_binding(self):
        self.issue(7)
        self.issue(8)
        q = self.call("start", issues=[7, 8])["queue"]
        def attempt():
            try:
                return self.claim(q, 7)["next"]
            except ValueError:
                return None
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            results = [f.result() for f in [pool.submit(attempt), pool.submit(attempt)]]
        self.assertCountEqual(results, [7, None])
        import sqlite3
        from contextlib import closing
        with closing(sqlite3.connect(self.root / ".cache/workflows/issue-queues.sqlite3")) as db, db:
            db.execute("DELETE FROM bindings")
        self.tracker[7]["title"] = "renamed"
        recovered = self.call("resume", queue=q)
        self.assertEqual(recovered["next"], 7)
        self.assertEqual(recovered["issues"][0]["status"], "active")
        self.assertEqual(len(list((self.root / ".cache/workflows/active").glob("*.json"))), 1)

    def test_script_finds_primary_from_linked_subdirectory(self):
        def git(*args):
            subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)
        git("init", "-b", "dev")
        git("-c", "user.name=Queue Test", "-c", "user.email=test@example.org",
            "-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", "init")
        linked = self.root / "linked"
        git("worktree", "add", "--detach", str(linked))
        nested = linked / "src"
        nested.mkdir()
        with patch.object(driver, "run", side_effect=lambda args, cwd: subprocess.check_output(
                args, cwd=nested, text=True)):
            self.assertEqual(driver.primary_worktree().resolve(), self.root.resolve())
