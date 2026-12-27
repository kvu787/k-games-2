"""The math of closed NURBS curves. Nothing in here knows about scenes, layers or objects."""

import numpy as np


class Nurbs:
    """A closed NURBS curve, as Blender sees it.

    Between two knots, a NURBS curve is a fraction of two polynomials. This works out their coefficients once, so
    evaluating the curve anywhere is quick, and exact except for rounding.
    """

    def __init__(self, points, weights, order, mode="UNIFORM"):
        """The mode is UNIFORM, ENDPOINT or BEZIER, like the options of a spline in Blender."""
        points, weights = np.asarray(points, np.float64), np.asarray(weights, np.float64)
        count = len(points)
        knots = _knots(count, order, mode)
        spans = np.arange(order - 1, count + order - 1)
        spans = spans[knots[spans + 1] > knots[spans]]
        # Where each span starts, how long it is, and where the last one ends.
        self.starts = knots[spans]
        self.lengths = knots[spans + 1] - knots[spans]
        self.end = self.starts[-1] + self.lengths[-1]

        # Multiplying by the weights makes x, y and the weight normal polynomials. Dividing comes last.
        weighted = np.column_stack([points * weights[:, None], weights])
        # Coefficients by span, power of the place inside of the span (from 0 to 1), and x, y or weight.
        self._coefficients = np.zeros((len(spans), order, 3))
        for offset, basis in _bases(knots, spans, order).items():
            self._coefficients += basis[:, :, None] * weighted[(spans + offset) % count][:, None, :]

    def samples(self, resolution):
        """Where Blender puts the points of a curve with this resolution."""
        return (self.starts[:, None] + self.lengths[:, None] * np.arange(resolution) / resolution).ravel()

    def points(self, u):
        """The (x, y) at every u, which goes from the first start to the end."""
        values = self._evaluate(self._coefficients, *self._locate(u))
        return values[:, :2] / values[:, 2:]

    def motion(self, u):
        """The (x, y) at every u, and its first and second derivative. The order has to be 3 or higher."""
        span, inside = self._locate(u)
        powers = np.arange(1, self._coefficients.shape[1])[None, :, None]
        first = self._coefficients[:, 1:] * powers
        second = first[:, 1:] * powers[:, :-1]
        lengths = self.lengths[span][:, None]
        values = self._evaluate(self._coefficients, span, inside)
        velocity = self._evaluate(first, span, inside) / lengths
        acceleration = self._evaluate(second, span, inside) / lengths**2
        # The quotient rule, because x and y are still multiplied by the weight.
        weight = values[:, 2:]
        points = values[:, :2] / weight
        velocity[:, :2] = (velocity[:, :2] - velocity[:, 2:] * points) / weight
        acceleration = acceleration[:, :2] - 2 * velocity[:, 2:] * velocity[:, :2] - acceleration[:, 2:] * points
        return points, velocity[:, :2], acceleration / weight

    def turns(self):
        """By how many degrees the curve suddenly changes its direction at the start of each span."""
        # Not exactly at the knots, because where points are on top of each other, the curve has no direction.
        ways = [self.motion(self.starts + self.lengths * inside)[1] for inside in (1e-4, 1 - 1e-4)]
        after, before = ways[0], np.roll(ways[1], 1, 0)
        cross = before[:, 0] * after[:, 1] - before[:, 1] * after[:, 0]
        return np.abs(np.degrees(np.arctan2(cross, (before * after).sum(1))))

    def _locate(self, u):
        """The span of each u, and how far it is inside, from 0 to 1."""
        span = np.clip(np.searchsorted(self.starts, u, "right") - 1, 0, len(self.starts) - 1)
        return span, (u - self.starts[span]) / self.lengths[span]

    @staticmethod
    def _evaluate(coefficients, span, inside):
        result = coefficients[span, -1]
        for power in range(coefficients.shape[1] - 2, -1, -1):
            result = result * inside[:, None] + coefficients[span, power]
        return result


def _knots(count, order, mode):
    """The same knots as in Blender's calculate_knots() for a cyclic curve."""
    repeats = order - 1 if mode == "BEZIER" else 1
    is_endpoint = mode == "ENDPOINT"
    head = order - 1 if is_endpoint else min(2, repeats)
    tail = 2 * order - 1
    knots = np.zeros(count + 2 * order - 1)
    first = int(is_endpoint)
    current, left = float(first), head
    for i in range(first, len(knots) - tail):
        knots[i] = current
        left -= 1
        if left == 0:
            current += 1
            left = repeats
    # The curve starts over at the end.
    knots[len(knots) - tail :] = current + knots[:tail] - knots[0]
    return knots


def _bases(knots, spans, order):
    """The B-spline basis functions that aren't 0 in the given spans, as polynomials: {offset of the point: ...}.

    This is the Cox-de Boor recursion, but with coefficients instead of numbers.
    """
    starts, lengths = knots[spans], (knots[spans + 1] - knots[spans])[:, None]
    nothing = np.zeros((len(spans), order))
    bases = {0: nothing.copy()}
    bases[0][:, 0] = 1
    for degree in range(1, order):
        higher = {}
        for offset in range(-degree, 1):
            i = spans + offset
            result = nothing.copy()
            for basis, first, sign in ((bases.get(offset), i, 1), (bases.get(offset + 1), i + 1, -1)):
                if basis is None:
                    continue
                width = knots[first + degree] - knots[first]
                factor = np.divide(1, width, out=np.zeros_like(width), where=width != 0)[:, None]
                from_edge = starts - knots[first] if sign == 1 else knots[first + degree] - starts
                result += factor * from_edge[:, None] * basis
                result[:, 1:] += factor * sign * lengths * basis[:, :-1]
            higher[offset] = result
        bases = higher
    return bases
