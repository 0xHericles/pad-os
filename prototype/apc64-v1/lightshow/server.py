"""Localhost-only visual simulator and controller UI (stdlib, no web deps)."""
from __future__ import annotations

import json
import logging
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread, Event, Lock
from time import monotonic, sleep
from urllib.parse import urlparse

from .engine import Engine, LED

LOG = logging.getLogger(__name__)
PAGE = Path(__file__).resolve().parent.parent / 'web' / 'index.html'


class App:
    def __init__(self, engine: Engine, hw=None, rate=25):
        self.engine = engine
        self.hw = hw
        self.rate = rate
        self.stopping = Event()
        self.last_frame = engine.frame()
        self.lock = Lock()
        self.thread = None
        self.paused = False
        self.last_error = None

    def start(self):
        if self.hw:
            self.hw.connect()
        self.thread = Thread(target=self._run, name='lightshow-render', daemon=True)
        self.thread.start()

    def _run(self):
        while not self.stopping.is_set():
            t = monotonic()
            try:
                if self.hw:
                    self.hw.poll(self.engine)
                frame = self.engine.frame(now=t) if not self.paused else tuple(LED(0, 0, 0.) for _ in range(64))
                if self.hw:
                    self.hw.paint(frame)
                with self.lock:
                    self.last_frame = frame
            except Exception as exc:
                self.last_error = str(exc)
                LOG.exception('Render/MIDI failure: stopping light show')
                self.stopping.set()
                if self.hw:
                    self.hw.close()  # fail closed: release MIDI ports and held notes
                break
            self.stopping.wait(max(.001, 1 / self.rate - (monotonic() - t)))

    def status(self):
        with self.lock:
            frame = self.last_frame
        return {
            'mode': 'hardware' if self.hw else 'simulation',
            'connected': bool(self.hw and self.hw.ready),
            'session_view': bool(self.hw.session_view) if self.hw else True,
            'firmware': '.'.join(map(str,self.hw.firmware)) if self.hw and self.hw.firmware else None,
            'routing': self.hw.midi_to if self.hw else 'no MIDI/audio',
            'paused': self.paused,
            'error': self.last_error,
            'frame': [l.json() for l in frame],
            **self.engine.status(),
        }

    def stop(self):
        self.stopping.set()
        if self.thread:
            self.thread.join(timeout=3)
        if self.hw:
            self.hw.close()


class Handler(BaseHTTPRequestHandler):
    app: App = None

    def log_message(self, format, *args):
        LOG.debug('WEB %s %s', self.address_string(), format % args)

    def _reply(self, code, data, content_type='application/json'):
        if content_type == 'application/json':
            data = json.dumps(data, separators=(',',':')).encode('utf-8')
        self.send_response(code)
        self.send_header('Content-Type',content_type+'; charset=utf-8')
        self.send_header('Content-Length',str(len(data)))
        self.send_header('Cache-Control','no-store')
        self.send_header('X-Content-Type-Options','nosniff')
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = urlparse(self.path).path
        if path in ('/','/index.html'):
            return self._reply(200,PAGE.read_bytes(),'text/html')
        if path == '/api/state':
            return self._reply(200,self.app.status())
        if path == '/health':
            return self._reply(200,{'ok':not self.app.stopping.is_set(),'error':self.app.last_error})
        return self._reply(404,{'error':'not found'})

    def do_POST(self):
        path = urlparse(self.path).path
        try:
            length = int(self.headers.get('Content-Length','0'))
            if length < 0 or length > 4096:
                raise ValueError('Invalid payload length')
            data = json.loads(self.rfile.read(length).decode('utf-8')) if length else {}
            if not isinstance(data,dict):
                raise ValueError('Expected object')
            if path == '/api/pad':
                # UI taps only create visual effects; NO virtual MIDI note is sent.
                self.app.engine.trigger(int(data['pad']),int(data.get('velocity',112)))
            elif path == '/api/config':
                self.app.engine.configure(bpm=data.get('bpm'), colorway=data.get('colorway'),
                                          effect=data.get('effect'))
            elif path == '/api/pause':
                if type(data.get('paused')) is not bool:
                    raise ValueError('paused must be boolean')
                self.app.paused = data['paused']
            else:
                return self._reply(404,{'error':'not found'})
            return self._reply(200,{'ok':True})
        except (ValueError,TypeError,KeyError,json.JSONDecodeError) as exc:
            return self._reply(400,{'error':str(exc)})


def serve(app: App, host='127.0.0.1', port=8787):
    class BoundHandler(Handler):
        pass
    BoundHandler.app = app
    server=ThreadingHTTPServer((host,port),BoundHandler)
    try:
        app.start()
        LOG.info('Open http://%s:%s/  (Ctrl+C to exit)', host,port)
        server.serve_forever(poll_interval=.2)
    except KeyboardInterrupt:
        LOG.info('Stopping')
    finally:
        server.server_close()
        app.stop()
