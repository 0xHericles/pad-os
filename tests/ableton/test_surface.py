"""Exercise native handoff against an isolated stock surface; no MIDI devices required."""
import importlib.util
import sys
from pathlib import Path
from types import ModuleType, SimpleNamespace
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parents[2] / 'crates' / 'cli' / 'assets' / 'live'


class NativeSurface:
    def __init__(self, *args, **kwargs):
        self.received = []
        self.sent = []

    def _do_send_midi(self, data):
        self.sent.append(tuple(data))
        return True

    def process_midi_bytes(self, data, callback):
        self.received.append(tuple(data))

    def on_identified(self, data):
        pass

    def update_display(self):
        pass

    def disconnect(self):
        pass


class Sink:
    def __init__(self):
        self.online = True
        self.events = []
        self.closed = False

    def send(self, number, velocity):
        self.events.append((number, velocity))

    def close(self):
        self.closed = True


class StockDrum:
    def __init__(self):
        self.claims = []
        self.translation_updates = 0

    def _update_note_translations(self):
        self.translation_updates += 1

    def _set_control_pads_from_script(self, value):
        self.claims.append(value)

    def _note_translation_for_button(self, button):
        return 120, 15


class GridTests(unittest.TestCase):
    def setUp(self):
        stock = ModuleType('APC64')
        stock.APC64, stock.Specification = NativeSurface, type('Specification', (), {'component_map': {}})
        drum = ModuleType('ableton.v3.control_surface.components.drum_group')
        drum.DrumGroupComponent = StockDrum
        bridge = ModuleType('test_native_flower.midi_out')
        bridge.IacOutput = Sink
        src = HERE / 'Flower_APC64'
        spec = importlib.util.spec_from_file_location('test_native_flower', src/'__init__.py', submodule_search_locations=[str(src)])
        module = importlib.util.module_from_spec(spec)
        self.addCleanup(patch.stopall)
        patch.dict(sys.modules, {'APC64':stock, drum.__name__:drum, bridge.__name__:bridge, spec.name:module}).start()
        spec.loader.exec_module(module)
        if not (src/'flower-timing.json').is_file():
            self.fail('Deployment omits Flower timing manifest')
        self.module = module
        self.surface = module.create_instance(object())
        self.track = SimpleNamespace(name='Note Grid', can_be_armed=True, arm=True,
            devices=[SimpleNamespace(name='Flower · Aurora 8×8', class_name='DrumGroupDevice')],
            input_routing_type=SimpleNamespace(display_name='IAC Driver (PAD OS)'),
            input_routing_channel=SimpleNamespace(display_name='Ch. 1'), playing_slot_index=-1)
        self.surface.song = SimpleNamespace(view=SimpleNamespace(selected_track=self.track), tracks=[self.track])
        self.surface.application = SimpleNamespace(view=SimpleNamespace(is_view_visible=lambda name: name=='Session'))
        self.drum = module.FlowerSpecification.component_map['Drum_Group']()
        self.surface.component_map={'Pad_Modes':SimpleNamespace(selected_mode='drum'), 'Drum_Group': self.drum,
            'Session':SimpleNamespace(update=lambda: None)}
        self.surface._session_ring=SimpleNamespace(track_offset=0, scene_offset=0, tracks=[self.track])
        self.surface.elements=SimpleNamespace(pads=SimpleNamespace(iterbuttons=lambda:[]))
        self.surface.on_identified(())
        self.stock_frame=[(0x96, pad, pad%10) for pad in range(64)]
        for msg in self.stock_frame:
            self.surface._do_send_midi(msg)

    def midi(self, msg):
        self.surface.process_midi_bytes(msg, None)

    def page(self, name, number):
        self.surface.component_map['Pad_Modes'].selected_mode = name
        self.midi((*self.module._MODE_PREFIX,number,0xf7))
        self.surface.update_display()

    def test_native_buttons_surface_and_64_grid_notes(self):
        self.surface.update_display()
        self.assertTrue(self.surface._flower_active)
        self.assertEqual(self.drum.claims, [True])
        self.drum._set_control_pads_from_script(False)
        self.assertEqual(self.drum.claims[-1], True)
        for id in range(64):
            key = SimpleNamespace(coordinate=(7-id//8,id%8))
            self.assertEqual(self.drum._note_translation_for_button(key), (id,6))
            self.midi((0x96, id, 111))
            self.midi((0x86, id, 0))
        self.assertEqual(self.surface._flower_out.events, [(36+id,v) for id in range(64) for v in (111,0)])
        self.assertEqual(self.surface.received, [])
        for native in ((0x90,91,127), (0x90,91,0), (0xB0,90,4), (0xE2,0,32)):
            self.midi(native)
        self.assertEqual(len(self.surface.received),4)
        self.assertTrue(all(msg[1]<64 for msg in self.surface.sent))
        self.assertTrue(self.surface._do_send_midi((0x96,100,53)))
        self.assertEqual(self.surface.sent[-1],(0x96,100,53))

    def test_held_pad_ownership_across_shift_and_native_led_restore(self):
        self.surface.update_display()
        self.midi((0x96, 0, 100))
        stock_led=(0x96, 0, 19)
        self.surface._do_send_midi(stock_led)
        self.assertNotEqual(self.surface.sent[-1],stock_led)
        self.midi((0x90,120,127))
        self.assertFalse(self.surface._flower_active)
        self.assertEqual(self.surface._flower_out.events,[(36,100),(36,0)])
        self.assertIn(stock_led,self.surface.sent)
        self.midi((0x86,0,0))
        self.midi((0x96,1,110))
        self.midi((0x90,120,0))
        self.surface.update_display()
        self.midi((0x86,1,0))
        self.assertEqual(self.surface.received,[(0x90,120,127),(0x96,1,110),(0x90,120,0),(0x86,1,0)])
        self.assertEqual(len(self.surface._flower_out.events),2)

    def test_wrong_rack_route_view_or_endpoint_fall_back_to_stock(self):
        self.surface._flower_page=1
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.surface._flower_page=5
        self.track.arm=False
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.track.arm=True
        self.track.devices[0].name='Different rack'
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.track.devices[0].name='Flower · Aurora 8×8'
        self.surface.song.file_path='/Music/Renamed performance.als'
        self.track.input_routing_channel.display_name='Ch. 2'
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.track.input_routing_channel.display_name='Ch. 1'
        with patch.object(self.module,'IacOutput',side_effect=RuntimeError('waiting for IAC')):
            self.midi((0x96,0,100))
            self.midi((0x86,0,0))
        self.assertEqual(self.surface.received,[(0x96,0,100),(0x86,0,0)])
        self.surface._flower_retry=0
        self.surface.update_display()
        self.assertTrue(self.surface._flower_active)
        self.surface.component_map['Pad_Modes'].selected_mode='session'
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.assertFalse(self.drum.claims[-1])
        self.assertEqual(self.drum._note_translation_for_button(SimpleNamespace(coordinate=(7,0))), (120,15))

    def test_detached_iac_companion_returns_next_pad_to_native(self):
        self.surface.update_display()
        self.midi((0x96,0,110))
        previous = self.surface._flower_out
        previous.online = False
        self.surface.update_display()
        self.assertFalse(self.surface._flower_active)
        self.assertTrue(previous.closed)
        self.midi((0x86,0,0))
        self.midi((0x96,1,110))
        self.midi((0x86,1,0))
        self.assertEqual(self.surface.received,[(0x96,1,110),(0x86,1,0)])

    def test_session_page_always_passes_all_64_keys_to_native_clip_launcher(self):
        self.surface.update_display()
        self.midi((0x96,0,90))
        self.page('session',0)
        self.assertFalse(self.surface._flower_active)
        self.assertEqual(self.surface._flower_out.events,[(36,90),(36,0)])
        for pad in range(64):
            pair=[(0x96,pad,100),(0x86,pad,0)]
            for message in pair:
                self.midi(message)
            self.assertEqual(self.surface.received[-2:],pair)
        self.assertEqual(len(self.surface._flower_out.events),2)
        self.page('drum',5)
        self.assertTrue(self.surface._flower_active)
        self.midi((0x96,0,110))
        self.assertEqual(self.surface._flower_out.events[-1],(36,110))

    def test_session_art_moves_across_grid_restores_every_slot_and_spares_queue(self):
        self.page('session', 0)
        self.surface.application.view.is_view_visible = lambda name: name == 'Arranger'
        for message in self.stock_frame:
            self.surface._do_send_midi(message)
        self.track.arm = False
        self.surface.song.view.selected_track = SimpleNamespace(name='Music')
        self.surface.sent.clear()
        clip = (42, .28, 'B1 · Abertura', 4.48, True)
        with patch.object(self.surface, '_flower_session_state', return_value=([clip], {43})) as state:
            self.surface.update_display()
            first = list(self.surface.sent)
            self.assertGreater(len(first), 3)
            self.assertNotIn(43, [m[1] for m in first])
            self.surface.update_display()
            self.assertEqual(self.surface.sent, first)
            state.return_value = ([(42,.64,clip[2],10.24,True)], {43})
            self.surface.update_display()
            self.assertGreater(len(self.surface.sent), len(first))
            pad = next(iter(self.surface._flower_session_leds))
            new_native = (0x9A, pad, 10)
            self.surface._do_send_midi(new_native)
            self.assertEqual(self.surface.sent[-1], new_native)
            state.return_value = ([], set())
            self.surface.update_display()
            expected = {m[1]:m for m in self.stock_frame}
            expected[pad] = new_native
            actual = {m[1]:m for m in self.stock_frame + self.surface.sent}
            self.assertEqual(actual, expected)
            self.assertFalse(self.surface._flower_session_leds)

    def test_session_unknown_leds_never_get_painted_or_left_lit(self):
        self.page('session', 0)
        self.surface._do_send_midi((0x96,42,21))
        self.surface.sent.clear()
        with patch.object(self.surface, '_flower_session_state',
                          return_value=([(42,.25,'B2 · Segunda frase',4,True)], set())):
            self.surface.update_display()
            self.assertEqual({m[1] for m in self.surface.sent}, {42})
            self.midi((0x90,120,127))
            self.assertEqual(self.surface.sent[-1], (0x96,42,21))

    def test_session_shadows_log_confirmed_writes_and_restore_exact_native_states(self):
        self.page('session', 0)
        native = [(0x96, 0, 32), (0x9A, 1, 51), (0x80, 2, 64), (0x96, 3, 12)]
        for msg in native:
            self.surface._do_send_midi(msg)
        self.surface.sent.clear()
        cue = (1, .25, 'A2 · Arpejo longo', 1.75, True)
        black, color = (0x90, 0, 0), (0x96, 1, 31)
        # Black on an already-dark pad counts as a MIDI command but not as newly extinguished.
        frame = {0:black, 1:color, 2:(0x90, 2, 0), 3:(0x90, 3, 0),
                 0x66:(0x90, 0x66, 0), 4:(0x90, 4, 0)}
        with patch.object(self.surface, '_flower_session_state', return_value=([cue], {3})) as state, \
                patch.object(self.module, 'session_highlights', return_value=frame), \
                self.assertLogs(self.module.log, 'INFO') as output:
            self.surface.update_display()
            self.assertEqual(self.surface.sent, [black, color, (0x90, 2, 0)])
            self.surface.update_display()
            self.assertEqual(len(self.surface.sent), 3)
            state.return_value = ([], set())
            self.surface.update_display()
            self.assertCountEqual(self.surface.sent[3:], native[:3])
        self.assertEqual(len(output.output), 2)
        self.assertIn('frame black=2 color=1 native-lit-to-black=1', output.output[0])
        self.assertIn('MIDI writes this frame off=2 color=1', output.output[0])
        self.assertIn('frame peaks black=2 color=1 native-lit-to-black=1', output.output[1])
        self.assertIn('native restore writes this frame off=1 color=2', output.output[1])
        self.assertFalse(self.surface._flower_session_leds)

    def test_shadow_retries_failed_hardware_write_before_counting_it(self):
        self.page('session', 0)
        for pad in (0, 1):
            self.surface._do_send_midi((0x96, pad, 49))
        frame = {0:(0x90, 0, 0), 1:(0x96, 1, 31)}
        with patch.object(NativeSurface, '_do_send_midi', side_effect=[False, True]) as send:
            restored, written = self.surface._flower_apply_session(frame)
        self.assertEqual((restored, written), ([0, 0], [0, 1]))
        self.assertEqual(set(self.surface._flower_session_leds), {1})
        self.assertEqual(send.call_count, 2)
        self.assertEqual(self.surface._flower_apply_session(frame), ([0, 0], [1, 0]))

    def test_stock_clip_markers_loops_queue_rename_and_off_bank(self):
        clip = SimpleNamespace(name='A1 · Arpejo curto', is_playing=True, looping=False,
                               start_marker=2, end_marker=10, playing_position=4)
        audio = SimpleNamespace(playing_slot_index=2, clip_slots=[None,None,SimpleNamespace(clip=clip)],
                                fired_slot_index=-1)
        tracks = [self.track,SimpleNamespace(playing_slot_index=-1),audio]
        self.surface.song.tracks = tracks
        self.surface._session_ring = SimpleNamespace(track_offset=1,scene_offset=1,tracks=tracks[1:])
        self.assertEqual(self.surface._flower_session_state(), ([(49,.25,clip.name,2,True)],set()))
        clip.looping = True
        clip.loop_start, clip.loop_end, clip.playing_position = 2, 6, 8
        audio.fired_slot_index = 3
        self.assertEqual(self.surface._flower_session_state(), ([(49,.5,clip.name,2,True)],{41}))
        self.surface._session_ring.scene_offset = 9
        self.assertEqual(self.surface._flower_session_state(), ([(25,.5,clip.name,2,False)],set()))
        clip.name = 'Arp renomeado'
        clip.file_path = '/Music/Samples/Session/A1.wav'
        self.assertEqual(self.surface._flower_session_state()[0][0][2], 'A1 · Arpejo curto')
        clip.name, clip.file_path = 'Flor · Pétala', '/Music/Samples/Session/Flower-Grid-Silence.wav'
        self.assertEqual(self.surface._flower_session_state(), ([],set()))


if __name__=='__main__':
    unittest.main()
