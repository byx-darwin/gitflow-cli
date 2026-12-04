"""Check documented rgf command paths and options against the installed parser."""

import argparse
from functools import lru_cache
import os
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
COMMAND = re.compile(r"(?:^|&&\s*|\|\|\s*|\$\(\s*|[;|]\s+)(rgf|gf|gitflow)\s+(?=[a-z-])")
OPTION = re.compile(r"(?<![\w-])(?:--[a-z][\w-]*|-[a-zA-Z])(?![\w-])")
# Natural-language trigger examples, even when shown in monospace.
TRIGGERS = {"rgf is broken"}


def examples(lines):
    fence = None
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fence = line.strip()[3:] if fence is None else None
            continue
        if fence in {"bash", "sh", "shell", "console", "zsh", ""}:
            yield number, line.split(" #", 1)[0].lstrip().removeprefix("$ ")
        elif fence is None:
            for span in re.findall(r"`([^`]+)`", line):
                yield number, span


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT / "skills")
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()
    binary = os.environ.get("GF_BIN") or str(ROOT / "target/debug/rgf")
    if not os.access(binary, os.X_OK):
        binary = shutil.which("rgf")
    if not binary:
        parser.error("build rgf or set GF_BIN to the binary")

    @lru_cache(maxsize=None)
    def help_for(path):
        # Only pass command names already discovered in the parent's help.
        result = subprocess.run([binary, *path, "--help"], capture_output=True,
                                text=True, check=True).stdout
        commands = set()
        options = set()
        section = None
        for line in result.splitlines():
            if line and not line[0].isspace():
                section = line.strip()
            if section == "Commands:" and (match := re.match(r"^  ([a-z][\w-]*)\s", line)):
                commands.add(match[1])
            if section == "Options:" and line.lstrip().startswith("-"):
                declaration = re.split(r"\s{2,}", line.strip(), maxsplit=1)[0]
                options.update(OPTION.findall(declaration))
        return commands, options

    groups, _ = help_for(())
    failures = []
    checked = 0
    files = sorted(args.root.rglob("*.md"))
    if not files or not groups:
        parser.error("no skill documents or CLI commands found")
    for file in files:
        lines = file.read_text().splitlines()
        if any("[PLANNED]" in line for line in lines[:10]):
            continue
        for number, sample in examples(lines):
            if sample in TRIGGERS or sample.startswith("#"):
                continue
            # Quick-reference tables sometimes omit the executable prefix.
            words = sample.split()
            if (len(words) >= 2 and words[0] in groups
                    and words[1] in help_for((words[0],))[0]):
                sample = "rgf " + sample
            sample = re.sub(r"""\"[^\"\n]*\"|'[^'\n]*'""", "VALUE", sample)
            for match in COMMAND.finditer(sample):
                # Stop at the next shell command, comment or prose annotation.
                tail = re.split(r"&&|\|\||;|\s\|\s|\s+#|\s+—|\s+→", sample[match.end():], maxsplit=1)[0]
                words = tail.split()
                if not words:
                    continue
                program = match[1]
                path = []
                commands, options = help_for(())
                while words and words[0] in commands:
                    path.append(words.pop(0))
                    commands, options = help_for(tuple(path))
                problem = None
                if program != "rgf":
                    problem = f"obsolete CLI {program}"
                elif commands and words and re.fullmatch(r"[a-z][\w-]*", words[0]):
                    problem = f"unknown subcommand {words[0]}"
                else:
                    unknown = sorted(set(OPTION.findall(" ".join(words))) - options)
                    if unknown:
                        problem = "unknown option " + ", ".join(unknown)
                checked += 1
                if problem:
                    failures.append(f"{file}:{number}: {' '.join([program, *path])}: {problem}")
                elif args.verbose:
                    print(f"{file}:{number}: {' '.join([program, *path])}")
    for failure in failures:
        print(failure)
    print(f"Checked {checked} CLI references across {len(files)} Markdown files; {len(failures)} mismatches")
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
