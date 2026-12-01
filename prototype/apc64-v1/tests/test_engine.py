import unittest
from types import SimpleNamespace
from lightshow.engine import Engine
from lightshow.bridge import NoteBridge

class EngineTests(unittest.TestCase):
    def test_wave_lights_up(self):
        e=Engine()
        t=1000.
        baseline=e.frame(now=t)
        e.trigger(0, 127, now=t)
        lit=e.frame(now=t+0.05)
        self.assertNotEqual(lit[0],baseline[0])
        self.assertTrue(any(s.color != 0 for s in lit))
        expired=e.frame(now=t+5)
        self.assertEqual(expired,baseline)

    def test_all_colorways_and_effects(self):
        e=Engine()
        for theme in ('neon','sunset','ice'):
            for effect in ('ripple','cross','spiral'):
                e.configure(colorway=theme,effect=effect,bpm=140)
                e.trigger(22,100,now=1000.)
                frame=e.frame(now=1000.5)
                self.assertEqual(len(frame),64)
                self.assertTrue(all(0<=l.color<128 and 0<=l.behavior<16 for l in frame))

    def test_config_rejects_invalid(self):
        e=Engine()
        with self.assertRaises(ValueError): e.configure(bpm=500)
        with self.assertRaises(ValueError): e.configure(effect='launchpad')

    def test_sample_bridge_is_whitelist(self):
        sent=[]
        bridge=NoteBridge(lambda *args: sent.append(args), base_note=36, channel=1)
        engine=Engine()
        def msg(t,ch,n,v): return SimpleNamespace(type=t,channel=ch,note=n,velocity=v)
        self.assertFalse(bridge.receive(msg('note_on',0,91,120),engine,now=1000.))
        self.assertFalse(bridge.receive(msg('note_on',6,72,120),engine,now=1000.))
        self.assertFalse(bridge.receive(msg('note_on',0,0,120),engine,now=1000.))
        self.assertEqual(sent,[])
        self.assertTrue(bridge.receive(msg('note_on',6,1,113),engine,now=1000.))
        self.assertEqual(sent,[(True,37,113,0)])
        bridge.receive(msg('note_off',6,1,0),engine,now=1000.1)
        self.assertEqual(sent[-1],(False,37,0,0))
        self.assertEqual(bridge.held,{})

    def test_raw_forward_and_cleanup(self):
        sent=[]
        b=NoteBridge(lambda *v: sent.append(v),raw=True)
        e=Engine()
        b.receive(SimpleNamespace(type='note_on',channel=6,note=63,velocity=90),e,1000)
        b.all_notes_off()
        self.assertEqual(sent,[(True,63,90,6),(False,63,0,6)])

if __name__ == '__main__': unittest.main()
