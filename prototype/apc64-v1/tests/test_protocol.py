import unittest
from types import SimpleNamespace
from lightshow.protocol import (xy_pad, pad_xy, parse_pad_message, led_message,
                                akai_command, parse_identity, parse_view)

class ProtocolTests(unittest.TestCase):
    def test_grid_orientation(self):
        self.assertEqual(xy_pad(0, 7), 0)
        self.assertEqual(xy_pad(7, 0), 63)
        for i in range(64):
            self.assertEqual(xy_pad(*pad_xy(i)), i)

    def test_pad_channel_filter(self):
        note = SimpleNamespace(type='note_on', channel=6, note=0, velocity=112)
        self.assertTrue(parse_pad_message(note).pressed)
        self.assertIsNone(parse_pad_message(SimpleNamespace(type='note_on', channel=0, note=0, velocity=112)))
        self.assertIsNone(parse_pad_message(SimpleNamespace(type='note_on', channel=6, note=64, velocity=127)))
        self.assertFalse(parse_pad_message(SimpleNamespace(type='note_on', channel=6, note=0, velocity=0)).pressed)

    def test_palette_channel_message(self):
        self.assertEqual(led_message(0, 45, 6), (0x96, 0, 45))
        self.assertEqual(led_message(63, 5, 10), (0x9A, 63, 5))
        self.assertEqual(led_message(63, 0, 6), (0x90, 63, 0))

    def test_sysex_allowlist(self):
        self.assertEqual(akai_command(0x1C, (1,)), (0x47,0,0x53,0x1C,0,1,1))
        for forbidden in (0x14, 0x18, 0x13, 0x10, 0x55):
            with self.assertRaises(ValueError):
                akai_command(forbidden, (1,))

    def test_identity(self):
        msg = SimpleNamespace(type='sysex', data=(0x7E,0,6,2,0x47,0x53,0,0x19,1,2,1,6,0,0))
        self.assertEqual(parse_identity(msg), (1,2,1,6))
        msg.data=(0x7E,0,6,2,0x47,0x29,0,0x19,1,2,1,6)
        self.assertIsNone(parse_identity(msg))

    def test_mode(self):
        self.assertEqual(parse_view(SimpleNamespace(type='sysex', data=(0x47,0,0x53,0x19,0,1,0))), 0)
        self.assertEqual(parse_view(SimpleNamespace(type='sysex', data=(0x47,0,0x53,0x19,0,1,9))), 9)

if __name__ == '__main__': unittest.main()
