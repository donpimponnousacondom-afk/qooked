#!/usr/bin/env python3
"""Makes assets/qooked/gfx/blue_noise.raw: 128 x 128 pixels of four independent blue noise values, one byte each.

Void and cluster after Robert Ulichney, "The void-and-cluster method for dither array generation" (1993): points are ranked by how
crowded their surroundings are. Takes a few seconds: python3 tools/noise/blue_noise.py
"""
import os
from multiprocessing import Pool

import numpy as np

N, SIGMA = 128, 1.9


def channel(seed):
    rng = np.random.default_rng(seed)
    d = np.minimum(np.arange(N), N - np.arange(N)).astype(np.float64)
    g = np.exp(-(d[:, None] ** 2 + d[None, :] ** 2) / (2 * SIGMA**2))
    # The kernel around every pixel is a window of the same picture laid out twice in both directions.
    twice = np.tile(g, (2, 2))
    around = lambda i: twice[N - i // N : 2 * N - i // N, N - i % N : 2 * N - i % N]
    ones = N * N // 10
    on = np.zeros(N * N, bool)
    on[rng.choice(N * N, ones, replace=False)] = True
    energy = sum((around(i) for i in np.flatnonzero(on)), np.zeros((N, N)))
    crowd = lambda: int(np.argmax(np.where(on, energy.ravel(), -1.0)))
    gap = lambda: int(np.argmin(np.where(on, 1e9, energy.ravel())))
    while True:  # move points from crowds into gaps until nothing changes
        a = crowd()
        on[a] = False
        energy -= around(a)
        b = gap()
        on[b] = True
        energy += around(b)
        if a == b:
            break
    rank = np.zeros(N * N, int)
    first, first_energy = on.copy(), energy.copy()
    for r in range(ones - 1, -1, -1):
        a = crowd()
        on[a] = False
        energy -= around(a)
        rank[a] = r
    on, energy = first, first_energy
    for r in range(ones, N * N):
        b = gap()
        on[b] = True
        energy += around(b)
        rank[b] = r
    return (rank * 256 // (N * N)).astype(np.uint8).reshape(N, N)


if __name__ == "__main__":
    with Pool(4) as pool:
        px = np.stack(pool.map(channel, [1, 2, 3, 4]), axis=-1)
    out = os.path.join(os.path.dirname(__file__), "../../assets/qooked/gfx/blue_noise.raw")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    px.tofile(out)
    for c in range(4):
        f = np.abs(np.fft.fft2(px[..., c] / 255.0 - 0.5)) ** 2
        r = np.hypot(np.fft.fftfreq(N)[:, None], np.fft.fftfreq(N)[None, :])
        print(f"channel {c}: low frequencies hold {f[(r < 0.1) & (r > 0)].mean() / f[r > 0].mean():.4f} of the average")
