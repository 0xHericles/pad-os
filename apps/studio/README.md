# Studio Performance view

Run `pad studio` and open the URL printed in the terminal. Use `pad studio path/to/show.json` to play a particular show and `--port` to change the listening port. The embedded client runs without Node or a separate asset server.

The **Simulator online** indicator means the native simulator is responding. The show title, ripple color and duration come from that runtime. Tap a pad to send a simulated press and release at the selected velocity. To play with the keyboard, Tab into the grid, move with the arrow keys, and press Enter or Space. Home and End move to the edges of the current row. The bottom-left pad is 0.

**Last hit** shows the pad, mapped note, velocity and channel confirmed by the runtime, including taps from other clients. Screen readers announce the latest confirmed tap when the hit count increases. Routing shows the base note and channel for the loaded show. After one successful tap, the hit count increases by one and the held-note count returns to zero. Studio sends events to the simulator only.

The Rust engine computes each frame. Studio adds that light to the graphite pad surface so dim LEDs stay brighter than unlit pads. With the system’s reduced-motion setting enabled, Studio hides the animated LEDs and marks the last pad. The runtime keeps advancing when the browser closes. Ctrl+C stops the process.

![A simulated pad strike sending note 63 while Aurora spreads across the grid](../../docs/images/studio-ripple.png)

[First-session setup](../../docs/guides/GETTING-STARTED.md) · [Desktop and mobile screenshots](../../README.md#studio-screenshots)

## Simulator HTTP API v1

| Request | Result |
| --- | --- |
| `GET /api/v1/state` | JSON snapshot of the running simulator. |
| `POST /api/v1/pads/{pad}/tap/{velocity}` | Triggers one tap and returns `{"ok":true}`. Pads range from 0 to 63 and velocity ranges from 1 to 127. |

The snapshot includes `version`, `mode`, `status`, `show_name`, `effect` (ID, hex color and duration in milliseconds), and `routing` (base note and one-based channel). The frame fields are `width`, `height`, and `pixels`, an array of six-digit hex RGB strings in row-major order from the top left. `hits` and `held_notes` count runtime events and active notes. `last_event` is null before the first tap, then contains `pad`, `note`, `velocity`, `channel` and `at_ms`.

The server binds to IPv4 loopback. Use the printed address or localhost on its port. A tap requires an HTTP Origin matching the Host, including the port. Both endpoints accept empty request bodies. The server limits requests to 240 per second across clients. Errors include a status code and a JSON `error` message.
