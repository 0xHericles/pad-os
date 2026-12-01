"""Mock the MIDI ports. These tests never require an APC64 or write to hardware."""
import sys
import unittest
from unittest.mock import patch
from lightshow.engine import Engine
from lightshow.midi_io import APC64Hardware

class Msg:
    def __init__(self, type, data=(), note=0, velocity=0, channel=0):
        self.type,self.data,self.note,self.velocity,self.channel=type,tuple(data),note,velocity,channel
    @classmethod
    def from_bytes(cls, raw):
        status,note,velocity=raw
        return cls('note_on',note=note,velocity=velocity,channel=status & 15)

class Port:
    def __init__(self, name, midi):
        self.name,self.midi,self.sent=name,midi,[]
        self.closed=False
    def send(self,msg):
        self.sent.append(msg)
        if msg.type=='sysex' and msg.data==(0x7e,0x7f,0x06,0x01):
            self.midi.input_callback(Msg('sysex',data=(0x7e,0,6,2,0x47,0x53,0,0x19,*self.midi.fw,0,0)))
    def close(self):self.closed=True

class FakeMido:
    Message=Msg
    def __init__(self, fw=(1,2,1,6)):
        self.fw=fw
        self.ports={}
        self.input_callback=None
    def get_input_names(self):return ['APC64 DAW']
    def get_output_names(self):return ['APC64 DAW']
    def open_output(self,name,virtual=False):
        if name!='APC64 DAW' and not virtual:raise AssertionError('Invalid output')
        port=Port(name,self)
        self.ports[name]=port
        return port
    def open_input(self,name,callback):
        if name!='APC64 DAW':raise AssertionError('Invalid input')
        self.input_callback=callback
        return Port(name+' IN',self)

class MockHardwareTests(unittest.TestCase):
    def _make(self, fake):
        hw=APC64Hardware(in_port='APC64 DAW',out_port='APC64 DAW',midi_to='virtual')
        with patch.dict(sys.modules,{'mido':fake}):
            hw.connect()
        return hw

    def test_hardware_handshake_led_and_live_samples_isolation(self):
        fake=FakeMido()
        hw=self._make(fake)
        self.assertEqual(hw.firmware,(1,2,1,6))
        physical=fake.ports['APC64 DAW']
        virtual=fake.ports['APC64 Lightshow to Live']
        self.assertTrue(any(x.type=='sysex' and x.data[3]==0x1c and x.data[-1]==1 for x in physical.sent))
        self.assertEqual(virtual.sent,[])
        e=Engine()
        fake.input_callback(Msg('note_on',note=7,channel=6,velocity=103))
        hw.poll(e)
        self.assertEqual(e.hit_count,1)
        self.assertEqual([(x.type,x.note,x.channel,x.velocity) for x in virtual.sent], [('note_on',43,0,103)])
        hw.paint(e.frame())
        self.assertTrue(any(x.type=='note_on' and x.channel==6 and x.note<=63 for x in physical.sent))
        self.assertEqual(len(virtual.sent),1)  # LED messages are not bridged to Live
        fake.input_callback(Msg('note_off',note=7,channel=6))
        hw.poll(e)
        self.assertEqual(virtual.sent[-1].type,'note_off')
        hw.close()
        self.assertTrue(any(x.type=='sysex' and x.data[3]==0x1c and x.data[-1]==0 for x in physical.sent))
        self.assertTrue(all(port.closed for port in fake.ports.values()))

    def test_reject_unknown_firmware_before_daw_on(self):
        fake=FakeMido((1,0,0,0))
        hw=APC64Hardware(in_port='APC64 DAW',out_port='APC64 DAW',midi_to='virtual')
        with patch.dict(sys.modules,{'mido':fake}):
            with self.assertRaisesRegex(RuntimeError,'Firmware'):
                hw.connect()
        physical=fake.ports['APC64 DAW']
        self.assertFalse(any(x.type=='sysex' and x.data[3]==0x1c and x.data[-1]==1 for x in physical.sent))
        self.assertTrue(physical.closed)

    def test_refuse_wrong_ports(self):
        with self.assertRaises(ValueError):
            APC64Hardware(in_port='APC64 Notes',out_port='APC64 DAW',midi_to='virtual')
        with self.assertRaises(ValueError):
            APC64Hardware(in_port='APC64 DAW',out_port='APC64 DAW',midi_to='APC64 MIDI')

if __name__=='__main__':unittest.main()
