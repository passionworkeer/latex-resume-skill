#!/usr/bin/env python3
"""Compile all public examples and regenerate actual-PDF thumbnails via the pure-Rust engine."""
import concurrent.futures
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / 'skills/latex-resume'
sys.path.insert(0, str(SKILL / 'scripts'))
from _rust_runner import find_or_build_binary
from templates import catalogue

OUT = ROOT / 'output/release-0.7.0'
OUT.mkdir(parents=True, exist_ok=True)
BIN = find_or_build_binary()


def build_one(job):
    item, lang = job
    target = OUT / f"{item['id']}-{lang}"
    command = [
        str(BIN), '--skill-dir', str(SKILL), 'build',
        '--source', str(SKILL / 'assets/templates' / f'example-{lang}.md'),
        '--template', item['id'],
        '--output', str(target),
        '--only-cached',
    ]
    process = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=240)
    if process.returncode:
        # Retry online once if cache missed
        command.remove('--only-cached')
        process = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=240)
    if process.returncode:
        (OUT / f"{item['id']}-{lang}-failure.txt").write_text(process.stdout + process.stderr, encoding='utf-8')
        return {'template': item['id'], 'example': lang, 'passed': False}
    report = json.loads((target / 'verification.json').read_text(encoding='utf-8'))
    return {
        'template': item['id'],
        'example': lang,
        'passed': report['passed'],
        'sha256': report['pdf_sha256'],
        'pages': report['page_count'],
    }


def main():
    selected = set(sys.argv[1:])
    items = [t for t in catalogue() if not selected or t['id'] in selected]
    jobs = [(t, lang) for t in items for lang in ('zh', 'en', 'styles', 'quant', 'quant-zh')]
    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        for result in pool.map(build_one, jobs):
            results.append(result)
            print(json.dumps(result), flush=True)
    (OUT / 'validation.json').write_text(json.dumps(results, indent=2) + '\n', encoding='utf-8')
    if not all(x['passed'] for x in results):
        sys.exit(1)
    for item in items:
        finance = item.get('category') == 'finance'
        for language, example in [('zh', 'quant-zh' if finance else 'zh'), ('en', 'quant' if finance else 'en')]:
            pdf_path = OUT / f"{item['id']}-{example}" / 'resume.pdf'
            thumb_dest = SKILL / 'assets/templates/thumbnails' / item['thumbnails'][language]
            subprocess.run([
                str(BIN), '--skill-dir', str(SKILL), 'thumbnail',
                '--pdf', str(pdf_path),
                '--output', str(thumb_dest),
                '--width', '320',
            ], check=True)


if __name__ == '__main__':
    main()
