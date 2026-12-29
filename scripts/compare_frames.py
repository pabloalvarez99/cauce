#!/usr/bin/env python3
"""Cells whose class differs between two raw frame files of `cauce-run`.

usage: compare_frames.py <reference.raw> <other.raw> <cells per frame> [every]
"""

import sys

reference, other = (open(path, "rb").read() for path in sys.argv[1:3])
cells = int(sys.argv[3])
every = int(sys.argv[4]) if len(sys.argv) > 4 else 1
for i in range(0, min(len(reference), len(other)) // cells, every):
    a, b = reference[i * cells : (i + 1) * cells], other[i * cells : (i + 1) * cells]
    differ = sum(x != y for x, y in zip(a, b))
    visible = sum(x > 0 for x in a)
    share = 100 * differ / visible if visible else 0.0
    print(f"frame {i}: visible {visible} differ {differ} ({share:.2f} %)")
