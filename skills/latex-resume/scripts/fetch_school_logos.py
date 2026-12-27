#!/usr/bin/env python3
"""Compatibility shim forwarding to `latex-resume fetch-school-logos` (pure-Rust core)."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from _rust_runner import exec_subcommand

if __name__ == '__main__':
    raise SystemExit(exec_subcommand('fetch-school-logos'))
