# MIDI simulator for midilog (CircuitPython on Adafruit Feather RP2040).
#
# Pretends to be the Yamaha piano: sends raw USB-MIDI Note On/Off messages
# so the Rust program on the PC can be tested without the real instrument.
#
# Sequence (repeats forever):
#   1. C major scale up and down
#   2. Major triads around the circle of fifths (C G D A E B F# C# G# D# A# F C)
#   3. 5 seconds of silence
#
# The NeoPixel lights up while a note is sounding:
#   blue  = scale note
#   color = chord, the hue follows its position on the circle of fifths
#
# Copy this file to the CIRCUITPY drive as code.py. Needs no libraries in lib/.

import time

import board
import digitalio
import neopixel_write
import usb_midi

CHANNEL = 0  # MIDI channel 1, like the piano
VELOCITY = 100

SCALE_NOTE_SEC = 0.3
SCALE_GAP_SEC = 0.05
CHORD_SEC = 0.8
CHORD_GAP_SEC = 0.1
PAUSE_SEC = 5

BRIGHTNESS = 0.02  # 0.0–1.0

midi_out = usb_midi.ports[1]

pixel_pin = digitalio.DigitalInOut(board.NEOPIXEL)
pixel_pin.direction = digitalio.Direction.OUTPUT


def set_pixel(rgb):
    r, g, b = (int(c * BRIGHTNESS) for c in rgb)
    neopixel_write.neopixel_write(pixel_pin, bytearray((g, r, b)))  # GRB order


def hue_to_rgb(step, steps):
    """Spread `steps` colors evenly around the color wheel."""
    h = (step * 6) / steps
    i = int(h)
    f = h - i
    up, down = int(255 * f), int(255 * (1 - f))
    return [
        (255, up, 0),
        (down, 255, 0),
        (0, 255, up),
        (0, down, 255),
        (up, 0, 255),
        (255, 0, down),
    ][i % 6]


def note_on(note):
    midi_out.write(bytes((0x90 | CHANNEL, note, VELOCITY)))


def note_off(note):
    # Note Off as 0x80. The P-45 may send Note On with velocity 0 instead;
    # switch to bytes((0x90 | CHANNEL, note, 0)) to test that variant.
    midi_out.write(bytes((0x80 | CHANNEL, note, 0)))


def play(notes, duration, gap, color):
    for n in notes:
        note_on(n)
    set_pixel(color)
    time.sleep(duration)
    for n in notes:
        note_off(n)
    set_pixel((0, 0, 0))
    time.sleep(gap)


C4 = 60
MAJOR_SCALE = (0, 2, 4, 5, 7, 9, 11, 12)


def play_scale():
    up = [C4 + step for step in MAJOR_SCALE]
    for note in up + up[-2::-1]:
        play([note], SCALE_NOTE_SEC, SCALE_GAP_SEC, (0, 0, 255))


def play_circle_of_fifths():
    root_pc = 0  # pitch class, C
    for step in range(13):  # 12 keys and back to C
        root = 48 + root_pc  # keep roots in C3..B3
        triad = [root, root + 4, root + 7]
        play(triad, CHORD_SEC, CHORD_GAP_SEC, hue_to_rgb(step % 12, 12))
        root_pc = (root_pc + 7) % 12


set_pixel((0, 0, 0))
while True:
    play_scale()
    play_circle_of_fifths()
    time.sleep(PAUSE_SEC)
