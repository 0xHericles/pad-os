"""Native Live APC64 surface with a selective overlay for the Flower drum rack."""
import json
import logging
from pathlib import Path
from time import monotonic

from APC64 import APC64, Specification
from ableton.v3.control_surface.components.drum_group import DrumGroupComponent

from .midi_out import IacOutput
from .session_lights import session_highlights
from .show import Show

log = logging.getLogger(__name__)
# Stock APC64 controls which can modify pad behavior or open a selection.
_MODIFIERS = frozenset((72, 73, 74, 75, 76, 120, 121))
_MODE_PREFIX = (0xF0, 0x47, 0, 0x53, 0x19, 0, 1)
_SESSION = 0
_DRUM = 5


class FlowerDrumGroup(DrumGroupComponent):
    """Keep Live's drum translations outside Flower; claim only its actual pad matrix."""
    _flower_claimed = False

    def set_flower_claimed(self, claimed):
        if claimed != self._flower_claimed:
            self._flower_claimed = claimed
            self._update_note_translations()
            self._set_control_pads_from_script(claimed)

    def _set_control_pads_from_script(self, takeover_pads):
        # Stock refreshes reset this flag, including when the selected device changes.
        return super()._set_control_pads_from_script(self._flower_claimed or takeover_pads)

    def _note_translation_for_button(self, button):
        if self._flower_claimed:
            row, column = button.coordinate
            return (7-row)*8 + column, 6
        return super()._note_translation_for_button(button)


class FlowerSpecification(Specification):
    component_map = dict(Specification.component_map, Drum_Group=FlowerDrumGroup)


def create_instance(c_instance):
    return FlowerAPC64(specification=FlowerSpecification, c_instance=c_instance)


def _mode(message):
    if len(message) == 9 and tuple(message[:7]) == _MODE_PREFIX and message[8] == 0xF7:
        return message[7]
    return None


def _grid_led(message):
    return len(message) == 3 and 0x80 <= message[0] <= 0x9F and 0 <= message[1] < 64


def _led_is_lit(message):
    return message[0] & 0xF0 == 0x90 and message[2] != 0


def _routing(track, modern, legacy):
    item = getattr(track, modern, None)
    return str(getattr(item, 'display_name', '') or getattr(track, legacy, ''))


def _flower_track(track):
    return track and track.name == 'Note Grid' and any(
        device.name == 'Flower · Aurora 8×8' and device.class_name == 'DrumGroupDevice' for device in track.devices
    )


class FlowerAPC64(APC64):
    def __init__(self, *args, **kwargs):
        self._flower_active = False
        self._flower_identified = False
        self._flower_page = None
        self._flower_modifiers = set()
        self._flower_down = set()
        self._flower_swallow_off = set()
        self._flower_stock_down = set()
        self._flower_stock_leds = {}
        self._flower_leds = {}
        self._flower_session_leds = {}
        self._flower_session_ring = None
        self._flower_session_peak = {}
        self._flower_logged_clips = set()
        self._flower_baseline_requested = False
        self._flower_out = None
        self._flower_retry = 0
        self._flower_errors = set()
        self._flower_logged_pads = set()
        self._flower_show = None
        self._flower_clips = {}
        try:
            timings = json.loads(Path(__file__).with_name('flower-timing.json').read_text(encoding='utf-8'))
            self._flower_show = Show(timings)
            self._flower_clips = {
                clip['name'].split(' · ', 1)[0].casefold(): clip['name']
                for clip in timings['session_clips']
                if clip['kind'] == 'AudioClip' and not clip['name'].startswith('Flor · ')
            }
        except Exception:
            log.exception('Flower: overlay initialization failed; using native APC64')
        super().__init__(*args, **kwargs)

    def on_identified(self, response_bytes):
        super().on_identified(response_bytes)
        self._flower_identified = True
        self._flower_session_reset()
        self._flower_page = None
        self._flower_leds.clear()
        log.info('Flower: native APC64 identified')

    def _flower_log_once(self, text):
        if text not in self._flower_errors:
            log.warning('Flower: %s', text)
            self._flower_errors.add(text)

    def _flower_context(self):
        if not self._flower_identified or self._flower_show is None or self._flower_modifiers:
            return False
        if not getattr(getattr(self, '_identification', None), 'is_identified', True):
            return False
        modes = self.component_map.get('Pad_Modes')
        if self._flower_page not in (None, _DRUM) or modes is None or modes.selected_mode != 'drum':
            return False
        track = self.song.view.selected_track
        if not (_flower_track(track) and track.can_be_armed and track.arm):
            return False
        source = _routing(track, 'input_routing_type', 'current_input_routing')
        channel = _routing(track, 'input_routing_channel', 'current_input_sub_routing')
        return 'IAC' in source.upper() and 'PAD OS' in source.upper() and channel.strip().lower() in (
            'ch. 1', 'ch 1', 'channel 1', '1',
        )

    def _flower_close_output(self):
        out, self._flower_out = self._flower_out, None
        if out is not None:
            try:
                out.close()
            except Exception:
                log.exception('Flower: IAC close failed')

    def _flower_connect(self, now):
        if self._flower_out is not None and not self._flower_out.online:
            self._flower_leave()
            self._flower_close_output()
            self._flower_retry = now + 2
            self._flower_log_once('IAC disconnected; native grid active')
        if self._flower_out is None and now >= self._flower_retry:
            self._flower_retry = now + 2
            try:
                self._flower_out = IacOutput()
            except Exception as err:
                self._flower_log_once('IAC unavailable; native grid active: %s' % err)
        return self._flower_out is not None

    def _flower_sync(self, now):
        try:
            wanted = self._flower_context() and self._flower_connect(now)
            if wanted and not self._flower_active:
                self.component_map['Drum_Group'].set_flower_claimed(True)
                self._flower_active = True
                self._flower_leds.clear()
                log.info('Flower: NOTE/drum page active, 64 exclusive physical pads')
            elif not wanted and self._flower_active:
                self._flower_leave(restore=self._flower_page in (None, _DRUM))
        except Exception as err:
            self._flower_log_once('overlay context unavailable: %s' % err)
            self._flower_leave()

    def _flower_leave(self, restore=True):
        if not self._flower_active:
            return
        self._flower_active = False
        self._flower_swallow_off.update(self._flower_down)
        for pad in tuple(self._flower_down):
            try:
                if self._flower_out:
                    self._flower_out.send(36 + pad, 0)
            except Exception as err:
                self._flower_log_once('IAC release failed: %s' % err)
        self._flower_down.clear()
        self._flower_show.clear()
        self._flower_leds.clear()
        self.component_map['Drum_Group'].set_flower_claimed(False)
        if restore:
            for message in self._flower_stock_leds.values():
                super()._do_send_midi(message)
            # A partial cache is expected if the overlay was enabled during identification.
            if len(self._flower_stock_leds) < 64:
                self._flower_refresh_stock_grid('Drum_Group')
        log.info('Flower: native drum routing restored')

    def _flower_refresh_stock_grid(self, component):
        try:
            for button, _position in self.elements.pads.iterbuttons():
                if button is not None:
                    button.clear_send_cache()
            if component == 'Drum_Group':
                self.component_map[component]._update_led_feedback()
            else:
                self.component_map[component].update()
        except Exception as err:
            self._flower_log_once('stock redraw: %s' % err)

    def _flower_session_reset(self):
        self._flower_session_leds.clear()
        self._flower_session_peak.clear()
        self._flower_session_ring = None
        self._flower_baseline_requested = False

    def _flower_change_page(self, mode, sending=False):
        if mode is not None and mode != self._flower_page:
            if mode != _DRUM:
                self._flower_leave(restore=False)
            if sending and self._flower_session_leds:
                self._flower_apply_session({})
            # An incoming report means the firmware already switched pages.
            # The new mode owns its LEDs; never replay the previous page into it.
            self._flower_session_reset()
            self._flower_stock_leds.clear()
            self._flower_stock_down.clear()
            self._flower_page = mode
            log.info('Flower: firmware page %s', mode)

    def _flower_is_session(self):
        modes = self.component_map.get('Pad_Modes')
        return self._flower_page in (None, _SESSION) and modes is not None and modes.selected_mode == 'session'

    def _do_send_midi(self, midi_event_bytes):
        self._flower_change_page(_mode(midi_event_bytes), sending=True)
        if _grid_led(midi_event_bytes) and self._flower_page in (None, _DRUM, _SESSION):
            pad = midi_event_bytes[1]
            underlying = tuple(midi_event_bytes)
            previous = self._flower_stock_leds.get(pad)
            self._flower_stock_leds[pad] = underlying
            if self._flower_active or (pad in self._flower_session_leds and previous == underlying):
                return True
            # Give new native feedback (e.g. queued launch or stop) immediate priority.
            self._flower_session_leds.pop(pad, None)
        return super()._do_send_midi(midi_event_bytes)

    def process_midi_bytes(self, midi_bytes, midi_processor):
        # The framework routes both individual and batched events through this method.
        self._flower_change_page(_mode(midi_bytes))
        if len(midi_bytes) == 3:
            status, number, velocity = midi_bytes
            kind = status & 0xF0
            if kind in (0x80, 0x90):
                pressed = kind == 0x90 and velocity > 0
                if number in _MODIFIERS:
                    if pressed:
                        self._flower_modifiers.add(number)
                        self._flower_leave()
                        if self._flower_session_leds:
                            self._flower_apply_session({})
                    else:
                        self._flower_modifiers.discard(number)
                if status in (0x86, 0x96) and 0 <= number < 64:
                    modes = self.component_map.get('Pad_Modes')
                    if (self._flower_page in (None, _DRUM) and modes is not None
                            and modes.selected_mode == 'drum' and self._flower_key(number, velocity if pressed else 0)):
                        return
                    if pressed and (self._flower_page not in (None, _DRUM) or not modes or modes.selected_mode != 'drum'):
                        self._flower_swallow_off.discard(number)
        return super().process_midi_bytes(midi_bytes, midi_processor)

    def _flower_key(self, pad, velocity):
        now = monotonic()
        if pad in self._flower_stock_down:
            if not velocity:
                self._flower_stock_down.discard(pad)
            return False
        if not velocity and pad in self._flower_swallow_off:
            self._flower_swallow_off.discard(pad)
            return True
        self._flower_sync(now)
        if not self._flower_active:
            if not velocity and pad in self._flower_swallow_off:
                self._flower_swallow_off.discard(pad)
                return True
            if velocity:
                self._flower_stock_down.add(pad)
            return False
        try:
            if velocity and pad not in self._flower_down:
                self._flower_down.add(pad)
                self._flower_swallow_off.discard(pad)
                self._flower_out.send(36 + pad, velocity)
                self._flower_show.press(pad, velocity, now)
                if pad not in self._flower_logged_pads:
                    self._flower_logged_pads.add(pad)
                    log.info('Flower: NOTE pad %d -> MIDI note %d', pad, 36 + pad)
            elif not velocity and pad in self._flower_down:
                self._flower_out.send(36 + pad, 0)
                self._flower_down.discard(pad)
                self._flower_show.release(pad, now)
            else:
                return True
            self._flower_draw(now)
        except Exception as err:
            self._flower_log_once('IAC/renderer failure: %s' % err)
            self._flower_leave()
            self._flower_close_output()
            self._flower_retry = now + 2
        return True

    def _flower_session_state(self):
        ring = self._session_ring
        visible_tracks = tuple(ring.tracks)[:8]
        first_scene = ring.scene_offset
        playing, protected = [], set()
        for track in self.song.tracks:
            column = visible_tracks.index(track) if track in visible_tracks else None
            scene = track.playing_slot_index
            fired = getattr(track, 'fired_slot_index', -1)
            # -2 is a queued track stop, -1 means no pending launch.
            if column is not None and first_scene <= fired < first_scene + 8:
                protected.add((7 - (fired - first_scene)) * 8 + column)
            if scene < 0:
                continue
            row = scene - first_scene
            visible = column is not None and 0 <= row < 8
            anchor = (7-row)*8 + column if visible else 24 + (column if column is not None else 3)
            clip = track.clip_slots[scene].clip
            if not clip or not clip.is_playing:
                continue
            triggered = getattr(clip, 'is_triggered', False)
            recording = getattr(clip, 'is_recording', False)
            if visible and (triggered or recording or fired == -2):
                protected.add(anchor)
            if recording or not getattr(clip, 'is_audio_clip', True):
                continue

            # Recognise these musical assets after they have been moved or renamed.
            # The silent audio clips used to draw the flower never become cues.
            name = clip.name
            if name not in self._flower_clips.values():
                path = getattr(clip, 'file_path', '')
                name = self._flower_clips.get(Path(path).stem.casefold()) if path else None
            if name is None or (triggered and name not in self._flower_session_peak):
                continue
            position = float(clip.playing_position)
            if clip.looping and position >= clip.loop_start:
                length = clip.loop_end - clip.loop_start
                elapsed = (position - clip.loop_start) % length if length > 0 else 0
            else:
                length = clip.end_marker - clip.start_marker
                elapsed = position - clip.start_marker
            if length > 0:
                elapsed = min(length, max(0.0, elapsed))
                playing.append((anchor, elapsed / length, name, elapsed, visible))
        return playing, protected

    def _flower_draw(self, now):
        for message in self._flower_show.frame(now):
            message = tuple(message)
            if not _grid_led(message):
                continue
            pad = message[1]
            if self._flower_leds.get(pad) != message:
                if super()._do_send_midi(message):
                    self._flower_leds[pad] = message

    def _flower_request_session_baseline(self):
        # Only paint pads whose original value has been observed. On first entry
        # stock's send cache may have omitted identical values from the last page.
        if len(self._flower_stock_leds) == 64 or self._flower_baseline_requested:
            return
        self._flower_baseline_requested = True
        session = self.component_map['Session']
        for button, (col, row) in self.elements.pads.iterbuttons():
            pad = (7 - row) * 8 + col
            if button is not None and pad not in self._flower_stock_leds:
                button.clear_send_cache()
                session.scene(row).clip_slot(col).launch_button.update()

    def _flower_apply_session(self, highlights, protected=()):
        # Keep the hardware output boundary independent of the effect renderer.
        highlights = {pad: msg for pad, msg in highlights.items()
                      if pad in self._flower_stock_leds and pad not in protected
                      and _grid_led(msg) and msg[1] == pad and 0 <= msg[2] <= 127}
        # Index 0 counts OFF, index 1 counts color. Only successful MIDI writes count.
        restored = [0, 0]
        written = [0, 0]
        for pad in self._flower_session_leds.keys() - highlights.keys():
            original = self._flower_stock_leds.get(pad)
            if original is not None and super()._do_send_midi(original):
                self._flower_session_leds.pop(pad, None)
                restored[_led_is_lit(original)] += 1
        for pad, message in highlights.items():
            if self._flower_session_leds.get(pad) != message and super()._do_send_midi(message):
                self._flower_session_leds[pad] = message
                written[_led_is_lit(message)] += 1
        return restored, written

    def _flower_session_draw(self):
        if not self._flower_is_session():
            if self._flower_session_leds and self._flower_page in (None, _SESSION):
                self._flower_apply_session({})
            return
        highlights, cues, protected = {}, set(), set()
        if (self._flower_identified and not self._flower_modifiers and self._flower_clips
                and any(_flower_track(t) for t in self.song.tracks)):
            ring = self._session_ring
            offsets = (ring.track_offset, ring.scene_offset)
            if self._flower_session_ring != offsets:
                self._flower_session_ring = offsets
                self._flower_baseline_requested = False
            clips, protected = self._flower_session_state()
            if clips:
                self._flower_request_session_baseline()
                highlights = session_highlights(clips, self._flower_stock_leds, protected=protected)
                cues = {cue[2] for cue in clips}
        restored, written = self._flower_apply_session(highlights, protected)
        for name in self._flower_session_peak.keys() - cues:
            peak_black, peak_color, peak_extinguished = self._flower_session_peak.pop(name)
            if name not in self._flower_logged_clips and (peak_black or peak_color):
                log.info('Flower: Session cue ended %s; frame peaks black=%d color=%d native-lit-to-black=%d; '
                         'native restore writes this frame off=%d color=%d',
                         name, peak_black, peak_color, peak_extinguished, *restored)
                self._flower_logged_clips.add(name)
        if not cues:
            return
        # The cache mirrors successfully transmitted overlay states, including explicit black.
        dark = [pad for pad, msg in self._flower_session_leds.items() if not _led_is_lit(msg)]
        black = len(dark)
        color = len(self._flower_session_leds) - black
        extinguished = sum(_led_is_lit(self._flower_stock_leds[pad]) for pad in dark)
        for name in cues:
            old_black, old_color, old_extinguished = self._flower_session_peak.get(name, (0, 0, 0))
            self._flower_session_peak[name] = (max(old_black, black), max(old_color, color),
                                               max(old_extinguished, extinguished))
            first_frame = old_black + old_color <= 1 < black + color
            first_shadow = not old_extinguished and extinguished
            if name not in self._flower_logged_clips and (first_frame or first_shadow) and any(written):
                log.info('Flower: Session artwork %s; frame black=%d color=%d native-lit-to-black=%d; '
                         'overlay MIDI writes this frame off=%d color=%d',
                         name, black, color, extinguished, *written)

    def update_display(self):
        super().update_display()
        now = monotonic()
        self._flower_sync(now)
        if self._flower_active:
            try:
                self._flower_draw(now)
            except Exception as err:
                self._flower_log_once('draw failed: %s' % err)
                self._flower_leave()
        else:
            try:
                self._flower_session_draw()
            except Exception as err:
                self._flower_log_once('Session clip tracking: %s' % err)
                self._flower_apply_session({})

    def disconnect(self):
        if self._flower_session_leds:
            self._flower_apply_session({})
        self._flower_leave()
        self._flower_close_output()
        super().disconnect()
