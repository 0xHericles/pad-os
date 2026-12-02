"""Exercise the two-surface link without an attached MIDI device or Live."""

import importlib.util
from pathlib import Path
import sys
from types import ModuleType
import unittest
from unittest.mock import Mock, patch


ROOT = Path(__file__).resolve().parents[2] / 'crates' / 'cli' / 'assets' / 'live'


def load_file(name, relative_path):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative_path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class TestIac(unittest.TestCase):
    def setUp(self):
        surfaces = []
        self.surfaces = surfaces

        class MockSurface:
            def __init__(self, c_instance):
                self._c_instance = c_instance
                surfaces.append(self)

            def disconnect(self):
                surfaces.remove(self)

        framework = ModuleType('_Framework.ControlSurface')
        framework.ControlSurface = MockSurface
        framework.get_control_surfaces = lambda: surfaces
        with patch.dict(sys.modules, {'_Framework.ControlSurface': framework}):
            self.primary = load_file('flower_test_iac_output', 'Flower_APC64/midi_out.py')
            self.companion = load_file('flower_test_iac_surface', 'Flower_IAC/__init__.py')
        self.host = Mock()

    def test_all_64_pairs_are_on_channel_one_and_in_order(self):
        relay = self.companion.create_instance(self.host)
        out = self.primary.IacOutput()
        for note in range(36, 100):
            out.send(note, 104)
            out.send(note, 0)
        out.close()
        relay.disconnect()
        messages = [call.args[0] for call in self.host.send_midi.call_args_list]
        self.assertEqual(messages, [msg for n in range(36, 100)
                                    for msg in [(0x90, n, 104), (0x80, n, 0)]])

    def test_missing_or_ambiguous_relays_are_refused(self):
        with self.assertRaises(RuntimeError):
            self.primary.IacOutput()
        self.companion.create_instance(self.host)
        self.companion.create_instance(Mock())
        with self.assertRaises(RuntimeError):
            self.primary.IacOutput()
        self.host.send_midi.assert_not_called()

    def test_online_requires_the_original_unique_registered_companion(self):
        relay = self.companion.create_instance(self.host)
        self.assertEqual(relay.suggest_output_port(), 'IAC Driver (PAD OS)')
        out = self.primary.IacOutput()
        self.assertTrue(out.online)
        other = self.companion.create_instance(Mock())
        self.assertFalse(out.online)
        other.disconnect()
        self.assertTrue(out.online)
        self.surfaces.remove(relay)
        self.assertFalse(out.online)
        self.surfaces.append(relay)
        relay.disconnect()
        self.companion.create_instance(Mock())
        self.assertFalse(out.online)
        out.close()
        self.assertFalse(out.online)

    def test_invalid_messages_are_never_sent(self):
        self.companion.create_instance(self.host)
        out = self.primary.IacOutput()
        for note, velocity in [(35, 0), (100, 127), (36, 128), (36, -1),
                               (True, 127), (36, True), (36.5, 127)]:
            with self.assertRaises(ValueError):
                out.send(note, velocity)
        self.host.send_midi.assert_not_called()

    def test_companion_disconnect_releases_held_once(self):
        relay = self.companion.create_instance(self.host)
        out = self.primary.IacOutput()
        out.send(39, 100)
        relay.disconnect()
        out.close()
        with self.assertRaises(RuntimeError):
            out.send(39, 0)
        self.assertEqual([c.args[0] for c in self.host.send_midi.call_args_list],
                         [(0x90,39,100), (0x80,39,0)])

    def test_primary_close_releases_before_companion_disconnect(self):
        relay = self.companion.create_instance(self.host)
        out = self.primary.IacOutput()
        out.send(90, 115)
        out.close()
        out.close()
        relay.disconnect()
        self.assertEqual([c.args[0] for c in self.host.send_midi.call_args_list],
                         [(0x90,90,115), (0x80,90,0)])

    def test_a_failed_release_does_not_skip_other_held_notes(self):
        self.companion.create_instance(self.host)
        out = self.primary.IacOutput()
        for note in (36, 37, 38):
            out.send(note, 100)
        self.host.send_midi.reset_mock()
        self.host.send_midi.side_effect = [RuntimeError('MIDI unavailable'), None, None]
        with self.assertRaisesRegex(RuntimeError, 'MIDI unavailable'):
            out.close()
        self.assertEqual({c.args[0] for c in self.host.send_midi.call_args_list},
                         {(0x80,36,0), (0x80,37,0), (0x80,38,0)})


if __name__ == '__main__':
    unittest.main()
