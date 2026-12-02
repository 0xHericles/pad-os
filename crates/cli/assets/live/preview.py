"""Terminal presentation for the bundled Session compositor."""

import json
import os
import sys
import time


# The first bank of the Flower set, as seen from the player. These swatches
# approximate the idle device LEDs in a terminal. They never go to a MIDI port.
IDLE_ART = (
    "vvvmmvvv",
    "mmvpmvmm",
    "mppyyppm",
    "vmpyopmv",
    "vvmmtmmv",
    "vmmvtvmm",
    "vggvtvgg",
    "vvggtggv",
)
IDLE_RGB = {
    "v": (76, 61, 121), "m": (141, 37, 125), "p": (152, 92, 71),
    "y": (154, 132, 29), "o": (169, 102, 30), "t": (13, 108, 101),
    "g": (27, 132, 92),
}
CUE_RGB = {
    CYAN: (25, 233, 255), MAGENTA: (255, 57, 212), VIOLET: (136, 108, 228),
    PEACH: (255, 163, 116), GOLD: (255, 165, 41), ORANGE: (246, 108, 3),
    SESSION_GREEN: (28, 232, 88),
}
SYMBOL = {"native": ".", "off": "x", "light": "*", "source": "@"}


def preview_frame(cue, beat, bpm):
    visible = 1 <= cue["track"] <= 8 and 1 <= cue["scene"] <= 8
    column = cue["track"] - 1
    origin = (8 - cue["scene"]) * 8 + column if visible else 24 + min(column, 7)
    playing = beat < cue["duration_beats"]
    native = {origin: (0x96, origin, SESSION_GREEN)} if visible else {}
    clips = [(origin, beat / cue["duration_beats"], cue["name"], beat, visible)] if playing else []
    overlay = session_highlights(clips, native)
    pads = []
    for pad in range(64):
        message = overlay.get(pad)
        state = "native"
        if message is not None:
            if message[2] == 0:
                state = "off"
            elif visible and pad == origin:
                state = "source"
            else:
                state = "light"
        pads.append({"pad": pad, "state": state, "midi": message})
    return {
        "cue": cue["id"], "beat": beat, "bpm": bpm,
        "duration_beats": cue["duration_beats"], "elapsed_seconds": beat * 60.0 / bpm,
        "playing": playing, "source_pad": origin if visible else None, "pads": pads,
    }


def cell_text(cell, use_color):
    state, pad = cell["state"], cell["pad"]
    if not use_color:
        return SYMBOL[state] + " "
    if state == "native":
        rgb = IDLE_RGB[IDLE_ART[7 - pad // 8][pad % 8]]
    elif state == "off":
        rgb = (0, 0, 0)
    else:
        status, _, color = cell["midi"]
        level = {0x93: .60, 0x94: .75, 0x95: .90, 0x96: 1.0}[status]
        rgb = tuple(round(component * level) for component in CUE_RGB[color])
    r, g, b = rgb
    mark = "@ " if state == "source" else "  "
    return f"\033[48;2;{r};{g};{b}m\033[30m{mark}\033[0m "


def draw(frame, use_color, redraw=False):
    lines = []
    for y in range(7, -1, -1):
        lines.append("".join(cell_text(cell, use_color) for cell in frame["pads"][y*8:y*8+8]))
    mode = "playing" if frame["playing"] else "idle"
    lines.append(f"{mode:<7} {frame['beat']:6.2f} / {frame['duration_beats']:g} beats")
    if redraw:
        sys.stdout.write(f"\033[{len(lines)}F")
    print("\n".join(lines), flush=True)


def main():
    request = json.load(sys.stdin)
    cue, beat, bpm = request["cue"], request["beat"], request["bpm"]
    if cue["id"] not in CUES:
        raise ValueError(f"{cue['id']} is missing from the Session compositor")
    if request["json"]:
        print(json.dumps(preview_frame(cue, beat or 0.0, bpm), separators=(",", ":")))
        return
    terminal = sys.stdout.isatty() and os.environ.get("TERM") != "dumb"
    color = terminal and "NO_COLOR" not in os.environ
    print(f"{cue['name']} at {bpm:g} BPM | Session bank 1")
    if not color:
        print(". native   x off   * light   @ playing pad")
    if beat is not None or not terminal:
        draw(preview_frame(cue, beat or 0.0, bpm), color)
        return
    start = time.monotonic()
    elapsed = 0.0
    while True:
        draw(preview_frame(cue, elapsed, bpm), color, redraw=elapsed > 0.0)
        if elapsed >= cue["duration_beats"]:
            return
        remaining = (cue["duration_beats"] - elapsed) * 60.0 / bpm
        time.sleep(min(0.1, remaining))
        elapsed = min(cue["duration_beats"], (time.monotonic() - start) * bpm / 60.0)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
