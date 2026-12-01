#!/usr/bin/env python3
"""Launch APC64 Lightshow simulator or opt-in APC64 hardware MIDI bridge."""
from __future__ import annotations
import argparse
import logging
import signal

from lightshow.engine import Engine
from lightshow.server import App, serve


def main():
    p=argparse.ArgumentParser(description='APC64-specific MIDI lightshow with safe Ableton note bridge')
    p.add_argument('--list-ports',action='store_true',help='Print MIDI port names (hardware deps required)')
    p.add_argument('--hardware',action='store_true',help='Control a verified APC64 physical DAW port')
    p.add_argument('--in-port',help='Exact APC64 DAW MIDI input name')
    p.add_argument('--out-port',help='Exact APC64 DAW MIDI output name')
    p.add_argument('--midi-to',help='Virtual (macOS/Linux) or existing loopMIDI name (Windows)')
    p.add_argument('--ack-live-surface-off',action='store_true',help='Confirm Ableton APC64 Control Surface is None')
    p.add_argument('--allow-unknown-firmware',action='store_true',help='Opt into unverified APC64 firmware')
    p.add_argument('--base-note',type=int,default=36,help='First output note (default: 36; Drum Rack)')
    p.add_argument('--note-channel',type=int,default=1,help='Outgoing MIDI note channel (default: 1)')
    p.add_argument('--raw-notes',action='store_true',help='Forward pads note 0..63 on MIDI channel 7 unchanged')
    p.add_argument('--bpm',type=int,default=120)
    p.add_argument('--colorway',choices=('neon','sunset','ice'),default='neon')
    p.add_argument('--effect',choices=('ripple','cross','spiral'),default='ripple')
    p.add_argument('--port',type=int,default=8787,help='Local preview web UI port')
    args=p.parse_args()
    logging.basicConfig(level=logging.INFO,format='%(levelname)s | %(message)s')
    if args.list_ports:
        from lightshow.midi_io import list_midi_ports
        print(list_midi_ports()); return
    engine=Engine(args.bpm,args.colorway,args.effect)
    hw=None
    if args.hardware:
        if not args.ack_live_surface_off:
            p.error('--hardware requires --ack-live-surface-off; disable Live APC64 Control Surface first')
        if not all((args.in_port,args.out_port,args.midi_to)):
            p.error('--hardware requires --in-port, --out-port and --midi-to')
        from lightshow.midi_io import APC64Hardware
        hw=APC64Hardware(in_port=args.in_port,out_port=args.out_port,midi_to=args.midi_to,
                          base_note=args.base_note,note_channel=args.note_channel,
                          raw_notes=args.raw_notes,
                          allow_unknown_firmware=args.allow_unknown_firmware)
    else:
        print('SIMULATION: no APC64 ports or Ableton MIDI notes are touched.')
    # SIGTERM must clean up APC64 DAW mode just like Ctrl+C.
    def _terminate(_signum, _frame):
        raise KeyboardInterrupt
    if hasattr(signal, "SIGTERM"):
        signal.signal(signal.SIGTERM, _terminate)
    serve(App(engine,hw),port=args.port)

if __name__ == '__main__':
    main()
