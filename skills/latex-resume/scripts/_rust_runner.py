"""Zero-dependency stdlib bridge to the pure-Rust `latex-resume` core binary."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

SKILL_ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = SKILL_ROOT.parents[1] if len(SKILL_ROOT.parents) >= 2 else SKILL_ROOT


def _exe_name() -> str:
    return 'latex-resume.exe' if os.name == 'nt' else 'latex-resume'


def find_or_build_binary() -> Path:
    env_bin = os.environ.get('LATEX_RESUME_BIN')
    if env_bin:
        p = Path(env_bin)
        if p.is_file():
            return p

    exe = _exe_name()
    candidates = [
        Path.cwd() / '.tools/bin' / exe,
        REPO_ROOT / 'target/release' / exe,
        REPO_ROOT / '.tools/bin' / exe,
        SKILL_ROOT / 'bin' / exe,
    ]
    for cand in candidates:
        if cand.is_file():
            return cand

    in_path = shutil.which('latex-resume')
    if in_path:
        return Path(in_path)

    cargo = shutil.which('cargo')
    if cargo and (REPO_ROOT / 'Cargo.toml').is_file():
        print('Building latex-resume Rust core (one-time release build)...', file=sys.stderr, flush=True)
        subprocess.run([cargo, 'build', '--release'], cwd=REPO_ROOT, check=True)
        built = REPO_ROOT / 'target/release' / exe
        if built.is_file():
            return built

    raise RuntimeError(
        'latex-resume Rust binary not found. Build it with `cargo build --release` '
        'from the repository root or set LATEX_RESUME_BIN.'
    )


def exec_subcommand(subcommand: str, argv: list[str] | None = None) -> int:
    binary = find_or_build_binary()
    args = [str(binary), '--skill-dir', str(SKILL_ROOT), subcommand]
    args.extend(sys.argv[1:] if argv is None else argv)
    result = subprocess.run(args)
    return result.returncode
