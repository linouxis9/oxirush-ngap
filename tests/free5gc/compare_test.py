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
            data = ''.join(json.dumps(pair) + '\n' for pair in pairs)
            (out / 'known').write_text('')
            result = subprocess.run(
                [sys.executable, '-I', Path(__file__).with_name('compare.py'),
                 '--known', out / 'known', '--output', out],
                input=data, capture_output=True, text=True,
            )
            self.report = (out / "report.json").read_text()
            return result

    def test_reports_omit_raw_pdus_and_ie_values(self):
        message = dict(octets='deadcafe00112233', pdu=0, procedure=9, message='ErrorIndication',
                       ies=[dict(id=85, value='deadcafe')])
        theirs = dict(message, accepted=True, ies=[dict(id=85, value='feedface', field='RANUENGAPID')])
        result = self.compare([(message, theirs)])
        self.assertNotEqual(result.returncode, 0)
        for text in [result.stdout, result.stderr, self.report]:
            self.assertNotIn('deadcafe', text)
            self.assertNotIn('feedface', text)

    def test_matching_refusals_are_not_a_peer_difference(self):
        message = dict(octets='01', pdu=0, procedure=9, message='ErrorIndication',
                       ies=[dict(id=85, value='0007')])
        ours = dict(octets='02', message='UEContextReleaseRequest', error='invalid container')
        theirs = dict(octets='02', accepted=False, error='invalid container')
        result = self.compare([(message, dict(message, accepted=True)), (ours, theirs)])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.report)[1]['outcome'], 'both-refuse')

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
