#!/usr/bin/env python3
"""Write the picture-subtitle test clips from picture.ts (run from this folder):

  picture-pgs.mkv  the picture with a Blu-ray (PGS) subtitle track
  picture-dvb.ts   the picture with a DVB subtitle track, in MPEG-TS

The subtitles are plain boxes (no words, nothing borrowed), placed on a 640x360
canvas: a white one with a black frame from 1001.7 s, then a smaller grey one in
its place from 1002.3 s, until the clear at 1002.9 s. The DVB track has only the
first, until a clear ffmpeg's encoder puts at 1003.24 s (it garbles a subtitle
that replaces another). Needs ffmpeg."""

import os
import struct
import subprocess

CANVAS = (640, 360)
TICKS = 90000


def segment(kind, pts, payload):
    return b"PG" + struct.pack(">IIBH", round(pts * TICKS), 0, kind, len(payload)) + payload


def rle(rows):
    """PGS run-length coding of rows of palette indices."""
    out = bytearray()
    for row in rows:
        i = 0
        while i < len(row):
            c, n = row[i], 1
            while i + n < len(row) and row[i + n] == c and n < 16383:
                n += 1
            if c == 0:
                out += bytes([0, n]) if n < 64 else bytes([0, 0x40 | n >> 8, n & 0xFF])
            elif n < 3:
                out += bytes([c]) * n
            else:
                out += bytes([0, 0x80 | n, c]) if n < 64 else bytes([0, 0xC0 | n >> 8, n & 0xFF, c])
            i += n
        out += b"\0\0"
    return bytes(out)


def boxed(w, h, fill):
    """A box `fill`-coloured inside a 4-pixel black (2) frame."""
    return [[2 if min(x, y, w - 1 - x, h - 1 - y) < 4 else fill for x in range(w)] for y in range(h)]


def show(pts, number, x, y, rows):
    w, h = len(rows[0]), len(rows)
    pcs = struct.pack(">HHBHBBBB", *CANVAS, 0x10, number, 0x80, 0, 0, 1) + struct.pack(">HBBHH", 0, 0, 0, x, y)
    wds = struct.pack(">BBHHHH", 1, 0, x, y, w, h)
    # Index 0 clear; 1 white, 2 black, 3 grey (Y, Cr, Cb, alpha).
    pds = struct.pack(">BB", 0, 0) + b"".join(
        struct.pack(">BBBBB", *e) for e in [(0, 16, 128, 128, 0), (1, 235, 128, 128, 255), (2, 16, 128, 128, 255), (3, 126, 128, 128, 255)]
    )
    data = struct.pack(">HH", w, h) + rle(rows)
    ods = struct.pack(">HBB", 0, 0, 0xC0) + len(data).to_bytes(3, "big") + data
    return b"".join(segment(k, pts, p) for k, p in [(0x16, pcs), (0x17, wds), (0x14, pds), (0x15, ods), (0x80, b"")])


def clear(pts, number):
    pcs = struct.pack(">HHBHBBBB", *CANVAS, 0x10, number, 0x00, 0, 0, 0)
    wds = struct.pack(">BBHHHH", 1, 0, 0, 0, 1, 1)
    return b"".join(segment(k, pts, p) for k, p in [(0x16, pcs), (0x17, wds), (0x80, b"")])


def mux(subtitles, codec, out):
    with open("subtitles.sup", "wb") as f:
        f.write(subtitles)
    ff = ["ffmpeg", "-v", "error", "-y", "-copyts", "-i", "picture.ts", "-i", "subtitles.sup"]
    subprocess.run(ff + ["-map", "0:v", "-map", "1:s", "-c:v", "copy", "-c:s", codec, "-muxdelay", "0", out], check=True)
    os.remove("subtitles.sup")


first = show(1001.7, 0, 220, 280, boxed(200, 40, 1))
mux(first + show(1002.3, 1, 270, 290, boxed(100, 30, 3)) + clear(1002.9, 2), "copy", "picture-pgs.mkv")
mux(first + clear(1002.3, 1), "dvbsub", "picture-dvb.ts")
