#!/usr/bin/env python3
"""Synchronize all 20 LaTeX template .tex files from declarative registry.json via Rust."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'skills/latex-resume/scripts'))
from _rust_runner import exec_subcommand

if __name__ == '__main__':
    raise SystemExit(exec_subcommand('sync-templates'))
