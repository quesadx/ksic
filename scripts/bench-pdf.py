#!/usr/bin/env python3
"""Deterministic PDF fixtures for the viewer measurements (M61-006 part 3).

    scripts/bench-pdf.py <dir>

writes into <dir>:
  text500.pdf   500 pages of Helvetica text, about 45 lines each (a lecture-notes size)
  slides200.pdf 200 landscape slides: a coloured title bar, big text and a vector chart
  images30.pdf  30 pages, each a full-page 1240x1754 RGB scan (Flate, 150 dpi A4), lightly grained so it
                does not compress to nothing, like a scanned book

Standard library only; the files are not kept in the repository.
"""
import random
import sys
import zlib
from pathlib import Path


def pdf(objects):
    """objects: bodies of objects 1..n. Returns the file bytes with a classic xref table."""
    out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for number, body in enumerate(objects, start=1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % number + body + b"\nendobj\n"
    start = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1)
    for offset in offsets:
        out += b"%010d 00000 n \n" % offset
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (
        len(objects) + 1,
        start,
    )
    return bytes(out)


def stream(data, extra=b""):
    return b"<< /Length %d %s>>\nstream\n" % (len(data), extra) + data + b"\nendstream"


def build(pages, width, height):
    """pages: list of (content bytes, (flate rgb bytes, w, h) or None).
    Objects: 1 catalog, 2 pages, 3 font, then per page: page, content, optional image."""
    objects = [b"", b"", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    kids = []
    for content, image in pages:
        page_no = len(objects) + 1
        kids.append(page_no)
        resources = b"/Font << /F1 3 0 R >>"
        if image:
            resources += b" /XObject << /Im0 %d 0 R >>" % (page_no + 2)
        objects.append(
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 %d %d] /Contents %d 0 R "
            b"/Resources << %s >> >>" % (width, height, page_no + 1, resources)
        )
        objects.append(stream(content))
        if image:
            data, w, h = image
            objects.append(
                stream(
                    data,
                    b"/Type /XObject /Subtype /Image /Width %d /Height %d "
                    b"/ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode " % (w, h),
                )
            )
    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>"
    objects[1] = b"<< /Type /Pages /Kids [%s] /Count %d >>" % (
        b" ".join(b"%d 0 R" % k for k in kids),
        len(pages),
    )
    return pdf(objects)


def esc(text):
    return text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)").encode()


WORDS = (
    "the of and a to in is you that it he was for on are as with his they at be this "
    "from have or by one had not but what all were when we there can an your which "
    "their said if do will each about how up out them then she many some so these"
).split()


def text_pages(n):
    rng = random.Random(7)
    pages = []
    for p in range(n):
        lines = [b"BT /F1 16 Tf 56 760 Td (Chapter %d, page %d) Tj ET" % (p // 10 + 1, p + 1)]
        for row in range(45):
            line = " ".join(rng.choice(WORDS) for _ in range(rng.randint(9, 14)))
            lines.append(b"BT /F1 10 Tf 56 %d Td (" % (730 - row * 15) + esc(line) + b") Tj ET")
        pages.append((b"\n".join(lines), None))
    return build(pages, 612, 792)


def image_pages(n, w=1240, h=1754):
    """A150-dpi A4 scans: page tone plus grain, and darker bands standing in for text."""
    rng = random.Random(11)
    tones = {
        base: bytes(max(0, min(255, base + v % 3 - 1)) for v in range(256))
        for base in (205, 238)
    }
    pages = []
    for p in range(n):
        rows = bytearray()
        for y in range(h):
            tone = tones[205 if (y // 40) % 3 == 0 else 238]
            rows += b"\x00" + rng.randbytes(w * 3).translate(tone)
        data = zlib.compress(bytes(rows), 1)
        content = b"q 612 0 0 792 0 0 cm /Im0 Do Q\nBT /F1 9 Tf 20 12 Td (scan %d) Tj ET" % (p + 1)
        pages.append((content, (data, w, h)))
    return build(pages, 612, 792)


def slide_pages(n):
    rng = random.Random(3)
    pages = []
    for p in range(n):
        shade = [rng.random() * 0.6 for _ in range(3)]
        lines = [
            b"%.2f %.2f %.2f rg 0 470 960 70 re f" % tuple(shade),
            b"1 1 1 rg BT /F1 34 Tf 40 490 Td (Slide %d) Tj ET" % (p + 1),
            b"0 g BT /F1 24 Tf 60 400 Td (A point about topic %d) Tj ET" % (p % 17),
            b"BT /F1 20 Tf 60 360 Td (A second, longer line that carries the idea of this slide) Tj ET",
        ]
        for bar in range(12):
            lines.append(
                b"%.2f 0.4 0.6 rg %d 60 40 %d re f" % (bar / 12.0, 80 + bar * 60, 20 + rng.randint(0, 200))
            )
        pages.append((b"\n".join(lines), None))
    return build(pages, 960, 540)


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, data in (
        ("text500.pdf", text_pages(500)),
        ("slides200.pdf", slide_pages(200)),
        ("images30.pdf", image_pages(30)),
    ):
        (out / name).write_bytes(data)
        print(name, len(data), "bytes")


if __name__ == "__main__":
    main()
