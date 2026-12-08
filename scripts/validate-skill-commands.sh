#!/usr/bin/env bash
# Preserve the documented entry point for local runs and CI.
set -eu
exec python3 "$(dirname "$0")/validate-skill-commands.py" "$@"
