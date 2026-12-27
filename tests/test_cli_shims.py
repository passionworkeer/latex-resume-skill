"""Zero-dependency stdlib tests for Python compatibility shims and declarative catalogues."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / 'skills/latex-resume/scripts'
sys.path.insert(0, str(SCRIPTS))

import logos
import templates


class CompatibilityShimsTests(unittest.TestCase):
    def test_template_registry_has_20_unique_entries_and_assets(self):
        items = templates.catalogue()
        self.assertEqual(len(items), 20)
        self.assertEqual(len({item['id'] for item in items}), 20)
        for item in items:
            self.assertIn(item['category'], {'finance', 'academic', 'general'})
            self.assertIn('mutedgray', item['layout']['colors'])
            for lic in item['license_files']:
                self.assertTrue((SCRIPTS.parent / 'assets/templates' / lic).is_file())
            self.assertTrue((SCRIPTS.parent / 'assets/templates' / item['filename']).is_file())
            for lang in ('zh', 'en'):
                thumb = SCRIPTS.parent / 'assets/templates/thumbnails' / item['thumbnails'][lang]
                self.assertTrue(thumb.is_file(), f"missing thumbnail for {item['id']} ({lang})")
                self.assertEqual(thumb.read_bytes()[:8], b'\x89PNG\r\n\x1a\n')

    def test_template_catalogue_defensive_copy(self):
        items = templates.catalogue()
        items[0]['layout']['margins']['left'] = 999
        self.assertEqual(templates.get_template('classic')['layout']['margins']['left'], 7)
        for bad in ['../resume.tex', '', None, True]:
            with self.assertRaises(ValueError):
                templates.get_template(bad)

    def test_logo_catalogue_validates_without_third_party_packages(self):
        entries = logos.catalogue()
        self.assertGreaterEqual(len(entries), 43)
        self.assertIn('github', entries)
        self.assertIn('bupt', entries)
        for bad in [b'<svg><script>alert(1)</script></svg>', b'<!DOCTYPE svg><svg/>']:
            with self.assertRaises(ValueError):
                logos.validate_svg(bad)

    def test_shims_expose_help_via_rust_core(self):
        for script in ['build.py', 'verify.py', 'preview.py', 'setup.py', 'add_custom_logo.py']:
            with self.subTest(script=script):
                res = subprocess.run(
                    [sys.executable, str(SCRIPTS / script), '--help'],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    timeout=30,
                )
                self.assertEqual(res.returncode, 0, res.stderr)
                self.assertIn('Usage:', res.stdout)

    def test_registry_json_is_valid_schema_v2(self):
        data = json.loads((SCRIPTS.parent / 'assets/templates/registry.json').read_text(encoding='utf-8'))
        self.assertEqual(data['schema_version'], 2)
        self.assertEqual(len(data['templates']), 20)


if __name__ == '__main__':
    unittest.main()
