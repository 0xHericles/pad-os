"""Exercise the packaged Flower note renderer against its sample timing manifest."""
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2] / 'crates' / 'cli' / 'assets' / 'live'
SPEC = importlib.util.spec_from_file_location('flower_show', ROOT / 'Flower_APC64' / 'show.py')
show = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(show)
TIMINGS = json.loads((ROOT / 'Flower_APC64' / 'flower-timing.json').read_text(encoding='utf-8'))


class FlowerLightTests(unittest.TestCase):
    def setUp(self):
        self.show = show.Show(TIMINGS)
        self.idle = self.show.frame(0.)

    def test_all_pads_idle_and_time_to_silence(self):
        self.assertEqual({m[2] for m in self.idle}, {53, 49, 33, 8, 61, 9})
        self.assertEqual(self.idle, tuple((0x93, n, show.SWATCHES[n]) for n in range(64)))
        for pad in TIMINGS['pads']:
            key = pad['id']
            seconds = pad['duration_ms'] / 1000.
            self.show.press(key, 127, 1.)
            self.assertEqual(self.show.frame(1.)[key], (0x96, key, show.SWATCHES[key]))
            self.assertNotEqual(self.show.frame(1. + seconds - .001)[key], self.idle[key])
            self.assertEqual(self.show.frame(1. + seconds + .001), self.idle)

    def test_gates_release_and_one_shots_play_to_end(self):
        for pad in TIMINGS['pads']:
            key = pad['id']
            end = pad['duration_ms'] / 1000.
            self.show.press(key, 90, 0.)
            self.show.release(key, .01)
            deadline = .01 + pad['release_ms'] / 1000.
            if pad['gate']:
                self.assertNotEqual(self.show.frame(.01)[key], self.idle[key])
                self.assertEqual(self.show.frame(deadline + .001)[key], self.idle[key])
            else:
                self.assertNotEqual(self.show.frame(.02)[key], self.idle[key])
            self.assertEqual(self.show.frame(end + 1.), self.idle)

    def test_overlapping_notes_retrigger_and_clip_playheads(self):
        self.show.press(0, 127, 0.)
        self.show.press(4, 127, .01)
        self.show.release(0, .02)
        self.show.press(0, 127, .03)
        frame = self.show.frame(.09)
        for i in [0, 4]:
            self.assertGreater(frame[i][0], 0x93)
        self.show.clear()
        clip1 = self.show.frame(0., [(23, 0.)])
        clip2 = self.show.frame(0., [(23, .5)])
        self.assertEqual(clip1[16][0], 0x96)
        self.assertEqual(clip2[20][0], 0x96)
        self.assertEqual(clip1[23][0], 0x96)
        self.assertEqual(clip2[:16], self.idle[:16])
        self.assertEqual(clip2[24:], self.idle[24:])
        self.assertEqual(self.show.frame(0.), self.idle)

    def test_group_motion_orientation(self):
        self.show.press(0,127,0.)
        t = next(p for p in TIMINGS['pads'] if p['id'] == 0)['duration_ms'] / 2000.
        frame = self.show.frame(t)
        self.assertNotEqual(frame[16], self.idle[16])
        self.assertEqual(frame[2], self.idle[2])
        self.show.clear()
        self.show.press(4,127,0.)
        t = next(p for p in TIMINGS['pads'] if p['id'] == 4)['duration_ms'] / 2000.
        frame = self.show.frame(t)
        self.assertNotEqual(frame[6], self.idle[6])
        self.assertEqual(frame[20], self.idle[20])


if __name__ == '__main__':
    unittest.main()
