"""Packing CLI failures retain structured diagnostics and receipts."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


class PackImageTests(unittest.TestCase):
    def test_symlink_loop_retains_failure_receipt(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            loop = root / 'loop'
            loop.symlink_to(loop.name)
            receipt = root / 'verify.json'
            run = subprocess.run([
                sys.executable, str(ROOT / 'tools/pack_image.py'),
                'verify', str(loop), '--receipt', str(receipt)],
                capture_output=True, text=True, timeout=10)
            self.assertEqual(run.returncode, 1, (run.stdout, run.stderr))
            self.assertEqual(run.stderr, '')
            result = json.loads(run.stdout)
            self.assertEqual(result['command'], 'verify')
            self.assertFalse(result['pass_'])
            self.assertIn(str(loop), result['error'])
            self.assertEqual(json.loads(receipt.read_text()), result)
