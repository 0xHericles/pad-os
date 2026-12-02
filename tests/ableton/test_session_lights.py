import importlib.util
import json
from pathlib import Path
import unittest

root = Path(__file__).resolve().parents[2] / 'crates' / 'cli' / 'assets' / 'live'
path = root / 'Flower_APC64' / 'session_lights.py'
spec = importlib.util.spec_from_file_location('session_lights', path)
api = importlib.util.module_from_spec(spec)
spec.loader.exec_module(api)


class SessionLightsTest(unittest.TestCase):
    def test_every_musical_clip_has_a_moving_figure_and_valid_grid_addresses(self):
        manifest = json.loads((root / 'Flower_APC64' / 'flower-timing.json').read_text(encoding='utf-8'))
        musical = [c for c in manifest['session_clips']
                   if c['kind'] == 'AudioClip' and not c['name'].startswith('Flor · ')]
        self.assertEqual(len(musical), 13)
        self.assertEqual({c['name'].partition(' · ')[0] for c in musical}, set(api.CUES))
        all_seen = set()
        for clip in musical:
            with self.subTest(clip=clip['name']):
                frames = [api.session_highlights([(23, p, clip['name'], p * clip['duration_beats'], True)], {})
                          for p in (0., .13, .34, .56, .78, .95)]
                bright = [{pad for pad, message in f.items() if message[2]} for f in frames]
                seen = set.union(*bright)
                self.assertTrue(all(len(pads) >= 4 for pads in bright))
                self.assertGreaterEqual(len(seen), 32)
                self.assertGreaterEqual(len({tuple(sorted(f.items())) for f in frames}), 4)
                all_seen.update(seen)
                for frame in frames:
                    for pad, (status, address, color) in frame.items():
                        self.assertEqual(pad, address)
                        self.assertIn(pad, range(64))
                        if color:
                            self.assertIn(status, api.BRIGHTNESS)
                            self.assertIn(color, range(1, 128))
                        else:
                            self.assertEqual(status, 0x90)
        self.assertEqual(all_seen, set(range(64)))

    def test_each_clip_moves_a_black_shape_without_erasing_the_whole_background(self):
        native = {pad: (0x96, pad, 49) for pad in range(64)}
        for name, cue in api.CUES.items():
            with self.subTest(name=name):
                masks = set()
                for step in range(65):
                    phase = step / 64.
                    frame = api.session_highlights([(23, phase, name, phase * cue[-1])], native)
                    dark = frozenset(p for p, m in frame.items() if m == (0x90, p, 0))
                    self.assertGreaterEqual(len(dark), 4)
                    self.assertLess(len(frame), 64)
                    masks.add(dark)
                self.assertGreaterEqual(len(masks), 5)
        self.assertEqual(api.session_highlights([], native), {})

    def test_concurrent_shadows_yield_to_every_other_figure_and_protected_feedback(self):
        clips = [(4, .55, 'A1'), (9, .77, 'B2')]
        frames = [api.session_highlights([clip], {}) for clip in clips]
        bright = [{p for p, m in f.items() if m[2]} for f in frames]
        dark = [{p for p, m in f.items() if not m[2]} for f in frames]
        self.assertTrue(bright[0] & dark[1])
        self.assertTrue(dark[0] & bright[1])
        composed = api.session_highlights(clips, {})
        for pad in bright[0] | bright[1]:
            self.assertGreater(composed[pad][2], 0)
        shadows = (dark[0] | dark[1]) - (bright[0] | bright[1])
        self.assertTrue(shadows)
        for pad in shadows:
            self.assertEqual(composed[pad], (0x90, pad, 0))
        protected = {next(iter(shadows)), 4, 9}
        self.assertEqual(api.session_highlights(clips, {}, protected),
                         {p: m for p, m in composed.items() if p not in protected})

    def test_native_source_markers_and_simultaneous_clips_have_deterministic_priority(self):
        native = {4: (0x99, 4, 49), 9: (0x96, 9, 8)}
        original = native.copy()
        clips = [(4, .55, 'A1 · Arpejo curto'), (9, .77, 'B2 · Segunda frase')]
        result = api.session_highlights(clips, native)
        self.assertEqual(result, api.session_highlights(clips[::-1], native))
        self.assertEqual(result[4], (0x95, 4, 49))
        self.assertEqual(result[9], (0x96, 9, 8))
        self.assertEqual(native, original)
        self.assertTrue(set(result) > {4, 9})
        # Ending one of the clips removes exactly that clip's contribution next refresh.
        self.assertNotEqual(result, api.session_highlights(clips[1:], native))
        self.assertEqual(api.session_highlights([], native), {})

    def test_long_clip_uses_musical_time_and_repeats_at_the_live_loop_start(self):
        initial = api.session_highlights([(30, 0., 'Ref · Intro inteira', 0., True)], {})
        later = api.session_highlights([(30, .05, 'Ref · Intro inteira', 3.6, True)], {})
        repositioned = api.session_highlights([(30, .05, 'Ref · Intro inteira', 2., True)], {})
        self.assertNotEqual(initial, later)
        self.assertNotEqual(later, repositioned)
        self.assertEqual(initial, api.session_highlights([(30, 0., 'Ref · Intro inteira', 0., True)], {}))

    def test_silent_art_is_idle_and_recording_or_queued_pads_keep_their_feedback(self):
        clip = (42, .24, 'A1 · Arpejo curto')
        all_pixels = api.session_highlights([clip], {})
        protected = {42, next(i for i in all_pixels if i != 42)}
        result = api.session_highlights([clip], {}, protected)
        self.assertEqual(result, {i: m for i, m in all_pixels.items() if i not in protected})
        self.assertFalse(api.session_highlights([(42, .2, 'Flor · Pétala')], {}))

    def test_offscreen_music_draws_without_a_fake_launch_marker(self):
        clip = (2, .31, 'B1 · Abertura', .3)
        native = {2: (0x99, 2, 23)}
        visible = api.session_highlights([clip + (True,)], native)
        offscreen = api.session_highlights([clip + (False,)], native)
        self.assertEqual(visible[2], (0x94, 2, 23))
        self.assertNotEqual(visible.get(2), offscreen.get(2))
        self.assertEqual({i: v for i, v in visible.items() if i != 2},
                         {i: v for i, v in offscreen.items() if i != 2})

    def test_undefined_positions_and_empty_native_led(self):
        self.assertFalse(api.session_highlights([(-1, .4, 'A1'), (64, .4, 'A1'),
                                                (8, float('nan'), 'A1'), (8, .4, 'A1', float('nan'))], {}))
        out = api.session_highlights([(3, .1, 'A1')], {3: (0x80, 3, 60)})
        self.assertEqual(out[3], (0x93, 3, api.SESSION_GREEN))


if __name__ == '__main__':
    unittest.main()
