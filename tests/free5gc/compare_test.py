"""Check the evidence reported by the free5GC comparison."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class Compare(unittest.TestCase):
    def compare(self, pairs):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            for i, reader in enumerate(('crate', 'free5gc')):
                data = ''.join(json.dumps(pair[i]) + '\n' for pair in pairs)
                (out / reader).write_text(data)
            (out / 'known').write_text('')
            return subprocess.run(
                [sys.executable, '-I', Path(__file__).with_name('compare.py'),
                 '--crate', out / 'crate', '--free5gc', out / 'free5gc',
                 '--known', out / 'known', '--output', out],
                capture_output=True, text=True,
            )

    def test_requires_an_ie_comparison(self):
        message = dict(octets='00', pdu=0, procedure=9, message='ErrorIndication', ies=[])
        result = self.compare([(message, dict(message, accepted=True))])
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('no IE values', result.stderr)

    def test_unexplained_value_difference_fails(self):
        message = dict(octets='01', pdu=0, procedure=9, message='ErrorIndication',
                       ies=[dict(id=85, value='0007')])
        theirs = dict(message, accepted=True, ies=[dict(id=85, value='0008', field='RANUENGAPID')])
        result = self.compare([(message, theirs)])
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stdout, r'\b1  differs\b')
        self.assertIn('IE values compared: 1', result.stdout)

    def test_counts_compared_values_and_reports_panics_separately(self):
        message = dict(octets='01', pdu=0, procedure=9, message='ErrorIndication',
                       ies=[dict(id=85, value='0007')])
        panic = dict(octets='02', accepted=False, error='panic: decoding failed')
        result = self.compare([(message, dict(message, accepted=True)),
                               (dict(message, octets='02'), panic)])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('PDUs compared: 2, IE values compared: 1', result.stdout)
        self.assertRegex(result.stdout, r'\b1  agree\b')
        self.assertRegex(result.stdout, r'\b1  free5gc-panic\b')


if __name__ == '__main__':
    unittest.main()
