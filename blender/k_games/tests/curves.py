"""Helps the tests that have to do with curves."""

import math

import numpy as np


def wavy(count, radius, waves=0.0, seed=0):
    """Control points around a circle, some of them closer to the middle."""
    turns = 2 * math.pi * np.arange(count) / count
    radii = radius * (1 + waves * np.random.default_rng(seed).uniform(-1, 1, count))
    return np.stack([np.cos(turns) * radii, np.sin(turns) * radii], 1)


def distances(points, line):
    """How far each point is from a line through many points."""
    starts, ways = line[:-1], np.diff(line, axis=0)
    result = []
    for part in np.array_split(points, max(1, len(points) // 200)):
        offsets = part[:, None] - starts
        along = np.clip((offsets * ways).sum(-1) / np.maximum((ways**2).sum(-1), 1e-300), 0, 1)
        result.append(np.linalg.norm(offsets - along[..., None] * ways, axis=-1).min(1))
    return np.concatenate(result)
