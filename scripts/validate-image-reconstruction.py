#!/usr/bin/env python3
"""Rebuild the fictional image reconstruction and its flowing-text edit using the Rust verifier."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / 'skills/latex-resume'
sys.path.insert(0, str(SKILL / 'scripts'))
from _rust_runner import find_or_build_binary


def find_tectonic() -> Path | None:
    exe = 'tectonic.exe' if os.name == 'nt' else 'tectonic'
    local = Path.cwd() / '.tools/bin' / exe
    if local.is_file():
        return local
    found = shutil.which('tectonic')
    return Path(found) if found else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=ROOT / 'output/image-reconstruction-validation')
    args = parser.parse_args()
    engine = find_tectonic()
    if not engine:
        parser.error('Run `latex-resume setup` first (Tectonic required).')
    binary = find_or_build_binary()
    source = ROOT / 'examples/image-reconstruction'
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    reports = []
    for variant in ('original', 'edited'):
        project = output / variant
        project.mkdir()
        for filename in ('main.tex', 'content.tex', 'expected-text.txt'):
            origin = source / filename
            if variant == 'edited' and filename != 'main.tex':
                origin = source / 'edit-test' / filename
            shutil.copyfile(origin, project / filename)
        shutil.copytree(SKILL / 'assets/fonts', project / 'fonts')
        build_dir = project / 'build'
        build_dir.mkdir()
        with (build_dir / 'build.log').open('w', encoding='utf-8') as log:
            subprocess.run([
                str(engine), '--untrusted', '--keep-logs', '--bundle',
                'https://data1b.fullyjustified.net/tlextras-2022.0r0.tar',
                '--outdir', str(build_dir), 'main.tex',
            ], cwd=project, stdout=log, stderr=subprocess.STDOUT, check=True)
        subprocess.run([
            str(binary), '--skill-dir', str(SKILL), 'verify',
            '--pdf', str(build_dir / 'main.pdf'),
            '--expected', str(project / 'expected-text.txt'),
            '--log', str(build_dir / 'main.log'),
            '--pages', '1',
            '--forbid-raster-images',
            '--report', str(build_dir / 'verification.json'),
            '--render', str(build_dir / 'preview'),
        ], check=True)
        report = json.loads((build_dir / 'verification.json').read_text(encoding='utf-8'))
        if report.get('embedded_raster_images', 0) != 0:
            raise ValueError('Reconstructed text must not be flattened into raster images')
        reports.append({
            'variant': variant,
            'passed': report['passed'],
            'pdf_sha256': report['pdf_sha256'],
            'embedded_raster_images': report['embedded_raster_images'],
        })
    (output / 'validation.json').write_text(json.dumps(reports, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
