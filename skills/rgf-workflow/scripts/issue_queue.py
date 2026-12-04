"""Drive the multi-issue entry of rgf-workflow. The agent executes one contract at a time."""
import argparse
from contextlib import closing
import graphlib
import hashlib
import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys


def run(args, cwd):
    result = subprocess.run(args, cwd=cwd, capture_output=True, encoding="utf-8")
    if result.returncode:
        raise ValueError(f"{args[0]} {args[1]} failed: {result.stderr.strip()}")
    return result.stdout


def primary_worktree():
    # Git emits an unquoted path in -z mode, including when called from a linked tree.
    first = run(["git", "worktree", "list", "--porcelain", "-z"], None).split("\0\0")[0]
    path = first.split("\0")[0]
    if not path.startswith("worktree ") or "bare" in first.split("\0"):
        raise ValueError("a primary Git working tree is required")
    return Path(path[len("worktree "):])


def number(text):
    value = str(text).removeprefix("#")
    if not re.fullmatch(r"[1-9][0-9]*", value) or int(value) > 2**63-1:
        raise ValueError(f"invalid issue number: {text}")
    return int(value)


def view(root, n):
    reply = json.loads(run(["rgf", "issue", "view", str(n), "--output", "json"], root))
    issue = reply["data"]
    if (reply.get("success") is not True or issue["number"] != n
            or issue["state"] not in {"open", "closed"} or not issue["url"]):
        raise ValueError(f"invalid tracker response for #{n}")
    return issue


def blockers(issue):
    result = set()
    for line in (issue.get("body") or "").splitlines():
        if line.strip().startswith("Blocked by:"):
            refs = line.strip()[len("Blocked by:"):].strip()
            if not re.fullmatch(r"#[1-9]\d*(?:\s*,\s*#[1-9]\d*)*", refs):
                raise ValueError(f"invalid Blocked by declaration on #{issue['number']}")
            result.update(number(ref.strip()) for ref in refs.split(","))
    return result


def priority(issue):
    tiers = {"priority:urgent": 1, "priority:high": 1, "priority:medium": 2, "priority:low": 3}
    ranks = []
    for label in issue.get("labels", []):
        name = label["name"].strip().lower()
        if name in tiers:
            ranks.append(tiers[name])
        elif match := re.fullmatch(r"(?:priority:\s*)?p([1-3])", name):
            ranks.append(int(match[1]))
    title_rank = re.match(r"^\[P([1-3])\]", issue["title"], re.I)
    if ranks:
        return min(ranks)
    return int(title_rank[1]) if title_rank else 4


def schedule(issues, fetch):
    """Rank only authorized open issues. Outside dependencies can block but never run."""
    dependencies = {n: blockers(issue) for n, issue in issues.items() if issue["state"] == "open"}
    states = {n: issue["state"] for n, issue in issues.items()}
    for refs in dependencies.values():
        for ref in sorted(refs - states.keys()):
            states[ref] = fetch(ref)["state"]
    waiting = {n: sorted(ref for ref in refs if states[ref] == "open")
               for n, refs in dependencies.items()}
    graph = {n: [ref for ref in refs if ref in dependencies] for n, refs in waiting.items()}
    try:
        order = list(graphlib.TopologicalSorter(graph).static_order())
    except graphlib.CycleError as err:
        raise ValueError("dependency cycle: " + " -> ".join(f"#{n}" for n in err.args[1])) from err
    ranks = {n: priority(issues[n]) for n in graph}
    effective = ranks.copy()
    for n in reversed(order):
        for prerequisite in graph[n]:
            effective[prerequisite] = min(effective[prerequisite], effective[n])
    return waiting, sorted(graph, key=lambda n: (effective[n], ranks[n], n))


def contracts(store, urls, ids):
    active, archived = {}, {}
    for path in sorted((store / "active").glob("*.json")):
        contract = json.loads(path.read_text(encoding="utf-8"))
        url = contract["phases"].get("1", {}).get("evidence", {}).get("issue_url")
        if url not in urls:
            continue
        if url in active:
            raise ValueError(f"multiple active contracts for {url}: {active[url]['workflow_id']}, {path.stem}")
        if contract["workflow_id"] != path.stem:
            raise ValueError(f"contract identity mismatch: {path}")
        active[url] = contract
    for path in (store / "archive").glob("*/*.json"):
        if path.stem in ids:
            archived[path.stem] = json.loads(path.read_text(encoding="utf-8"))
    return active, archived


def selection(db, queue):
    rows = db.execute("SELECT number, url, contract, checkpoint FROM members LEFT JOIN bindings USING(url) "
                      "WHERE queue=? ORDER BY number",
                      (queue,)).fetchall()
    if not rows:
        raise ValueError(f"unknown queue: {queue}")
    return rows


def inspect(db, root, queue, issues):
    rows = selection(db, queue)
    for n, url, _, _ in rows:
        if issues[n]["url"] != url:
            raise ValueError(f"tracker identity changed for #{n}; expected {url}")
    waiting, order = schedule(issues, lambda n: view(root, n))
    store = root / ".cache/workflows"
    active, archived = contracts(store, {url for _, url, _, _ in rows}, {cid for _, _, cid, _ in rows if cid})
    items = {}
    for n, url, cid, checkpoint in rows:
        issue = issues[n]
        entry = {"number": n, "url": url, "title": issue["title"], "blockers": waiting.get(n, [])}
        if checkpoint:
            entry["checkpoint"] = checkpoint
        contract = active.get(url)
        if contract:
            current_id = contract["workflow_id"]
            if cid and current_id != cid:
                raise ValueError(f"#{n} is already bound to {cid}; found {current_id}")
            db.execute("INSERT OR IGNORE INTO bindings(url,contract) VALUES(?,?)", (url, current_id))
            entry.update(status="active", contract=current_id, phase=contract["current_phase"])
        elif cid:
            record = archived.get(cid)
            if record and (record["workflow_id"] != cid
                           or record["phases"]["1"]["evidence"].get("issue_url") != url):
                raise ValueError(f"archived contract {cid} does not belong to #{n}")
            if issue["state"] == "closed":
                entry.update(status="closed", contract=cid)
            elif record:
                entry.update(status="awaiting_closure", contract=cid, phase=record["current_phase"])
            else:
                raise ValueError(f"missing progress contract {cid} for open issue #{n}")
        elif issue["state"] == "closed":
            entry["status"] = "closed"
        else:
            entry["status"] = "blocked" if waiting[n] else "ready"
        items[n] = entry
    # Finish eligible existing contracts before opening another. If a dependency
    # was added mid-repair, work only on the selected prerequisites of held items.
    closed_active = [n for n in items if items[n]["status"] == "active" and n not in waiting]
    running = [n for n in order if items[n]["status"] == "active"]
    eligible = [n for n in running if not waiting[n]]
    candidates = set(order)
    if running and not eligible:
        candidates = set()
        pending = list(running)
        while pending:
            for prerequisite in waiting[pending.pop()]:
                if prerequisite in waiting and prerequisite not in candidates:
                    candidates.add(prerequisite)
                    pending.append(prerequisite)
    ready = [n for n in order if n in candidates and items[n]["status"] == "ready"]
    next_issue = next(iter(closed_active or eligible or ready), None)
    return {"queue": queue, "root": str(root), "next": next_issue, "issues": list(items.values())}


def dispatch(root, args):
    store = root / ".cache/workflows"
    store.mkdir(parents=True, exist_ok=True)
    with closing(sqlite3.connect(store / "issue-queues.sqlite3", timeout=60)) as db, db:
        db.execute("""CREATE TABLE IF NOT EXISTS members (
            queue TEXT NOT NULL, number INTEGER NOT NULL, url TEXT NOT NULL,
            PRIMARY KEY(queue, number))""")
        db.execute("CREATE TABLE IF NOT EXISTS bindings(url TEXT PRIMARY KEY, contract TEXT NOT NULL, checkpoint TEXT)")
        db.execute("BEGIN IMMEDIATE")
        issues = None
        if args.action == "start":
            issues = {n: view(root, n) for n in sorted(set(args.issues))}
            urls = [i["url"] for i in issues.values()]
            queue = hashlib.sha256(json.dumps(urls).encode()).hexdigest()[:16]
            db.executemany("INSERT OR IGNORE INTO members(queue,number,url) VALUES(?,?,?)",
                           [(queue, n, i["url"]) for n, i in issues.items()])
        else:
            queue = args.queue
            if not queue:
                saved = [row[0] for row in db.execute("SELECT DISTINCT queue FROM members ORDER BY queue")]
                if len(saved) != 1:
                    raise ValueError(f"specify one saved queue from {saved}")
                queue = saved[0]
        if args.action == "checkpoint":
            target = next((row for row in selection(db, queue) if row[0] == args.issue), None)
            if not target or not target[2] or target[2] != args.contract:
                raise ValueError("checkpoint must match the selected issue and contract")
            active, _ = contracts(store, {target[1]}, set())
            if active.get(target[1], {}).get("workflow_id") != args.contract:
                raise ValueError("checkpoint requires an active contract")
            note = args.note.strip()
            if not 1 <= len(note) <= 1024:
                raise ValueError("checkpoint must contain 1 to 1024 characters")
            db.execute("UPDATE bindings SET checkpoint=? WHERE url=?", (note, target[1]))
            return {"queue": queue, "number": args.issue, "contract": args.contract, "checkpoint": note}
        if issues is None:
            issues = {n: view(root, n) for n, _, _, _ in selection(db, queue)}
        plan = inspect(db, root, queue, issues)
        if args.action == "claim":
            target = next((i for i in plan["issues"] if i["number"] == args.issue), None)
            if plan["next"] != args.issue or not target or target["status"] != "ready":
                raise ValueError(f"#{args.issue} cannot start; refresh queue {queue} and inspect its current contract")
            run(["rgf", "workflow", "create", "--title=" + target["title"], "--mode", args.mode,
                 "--skill-source", args.skill_source, "--issue-url", target["url"]], root)
            # Re-read by URL. A crash before the database commit is recoverable by the same lookup.
            plan = inspect(db, root, queue, issues)
        return plan


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("start").add_argument("issues", type=number, nargs="+")
    commands.add_parser("resume").add_argument("queue", nargs="?")
    claim = commands.add_parser("claim")
    claim.add_argument("queue")
    claim.add_argument("issue", type=number)
    claim.add_argument("--mode", choices=["fast", "standard", "full"], required=True)
    claim.add_argument("--skill-source", choices=["inline", "superpowers", "mattpocock"], required=True)
    checkpoint = commands.add_parser("checkpoint")
    checkpoint.add_argument("queue")
    checkpoint.add_argument("issue", type=number)
    checkpoint.add_argument("contract")
    checkpoint.add_argument("note")
    args = parser.parse_args()
    try:
        print(json.dumps(dispatch(primary_worktree(), args), ensure_ascii=False, indent=2))
    except (OSError, KeyError, TypeError, ValueError, sqlite3.Error) as error:
        parser.exit(1, f"workflow queue: {error}\n")


if __name__ == "__main__":
    main()
