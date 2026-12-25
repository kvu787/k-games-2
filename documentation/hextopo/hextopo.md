# Hex skins

Ways to model smooth, closed solids whose skin is made of hexagon cells, so that terrain can be
painted like a 2D hexel grid. The approaches are grouped into two classes:

1. Quad base: you model a quad subdivision surface
2. Triangle base: you model a triangle subdivision surface

Nothing here depends on one particular subdivision method.

Everything except 1C and 2B was prototyped far enough to make its picture and its numbers. The
prototypes were throwaway scripts and aren't in the repo.

# Short version

- **An entirely hexagon skin is possible for any closed solid.** The price is a few *odd corners*,
  where two or four cells meet instead of three. A solid without holes needs at least six of them. A
  donut needs none.
- **It works on the quad cages you already have.** Approach 1A gave 100% hexagons on all 86 closed,
  single-piece subdivision cages in `Worlds\Blender\Models`. 65 of them have just the minimum six
  odd corners. It also works on `k-games-1\Blender\Terrain.blend`.
- **Triangles have the jaggedness problem too, if you paint them.** Paint the vertices instead: the
  area around a vertex is a hexagon.
- **Recommendation:** build 1A first.

| Approach                     | You edit         | Hexagons    | Sizes      | Paint  | Work   |
| ---------------------------- | ---------------- | ----------- | ---------- | ------ | ------ |
| 1A Cut each quad once        | Quad cage        | 100%        | 2x to 8x   | stays  | medium |
| 1B Free cells                | Quad cage        | 85%         | 1.9x       | copied | medium |
| 1C Cells that follow strokes | Cage and strokes | not tested  | not tested | copied | large  |
| 2A Paint the vertices        | Triangle cage    | 99% or 100% | 3.4x, 6.1x | stays  | small  |
| 2B Sculpt and paint cells    | Cage and brush   | same as 2A  | not tested | stays  | medium |

- **Sizes**: how many times bigger the big cells are than the small ones (95th against 5th
  percentile of area). 1A was measured on six cages. The others come from one example each, so treat
  them as rough.
- **Paint**: what happens to paint when you move things. *Stays*: cells keep their identity.
  *Copied*: cells are rebuilt, and each one copies the nearest old cell.
- **Work**: a guess at how much there is to build on top of the shared parts.

# Why hexagons paint better

![The same shapes painted on squares, triangles and hexagons](image/cells_compared.png)

The same shapes painted with cells of equal area. Below, one rock with one painting rule.

| Cell     | Best direction | Worst direction | Sharpest turn | Can cells touch only at a corner? |
| -------- | -------------- | --------------- | ------------- | --------------------------------- |
| Square   | 1.00           | 1.40            | 90 degrees    | yes                               |
| Triangle | 1.14           | 1.41            | 120 degrees   | yes                               |
| Hexagon  | 1.15           | 1.33            | 60 degrees    | no                                |

The two direction columns are the length of a painted border divided by the length of the true line.
All three cells average 1.27, so hexagons don't make borders shorter. They make them *even*: a
border looks about the same in every direction, never turns sharply, and never falls apart into
cells that only touch at a point.

# Can a skin be entirely hexagons?

Yes. One rule decides what's possible. For any closed skin, add up:

- `6 - sides` for every cell
- `6 - 2 * cells` for every corner, where `cells` is how many cells meet there

The total is always `12 * (1 - holes)`, no matter how many cells there are. An ordinary corner joins
three cells and adds 0, so:

- If every corner is ordinary, a solid without holes needs twelve pentagons, like a soccer ball.
- A corner that joins only two cells adds 2. Six of those cover the 12, and then every cell can be a
  hexagon.
- A donut's total is 0, so it can be perfect. Every further hole takes six corners that join four
  cells (-2 each).

`k-games-1\Blender\MinimalHexSolid.blend` is the smallest example: three hexagons, two ordinary
corners and six 2-way corners. Refining it gives 12, 48, 192 and 768 cells, always all hexagons, and
always with the same six odd corners. After the first picture, which shows the three original
hexagons, cells that touch an odd corner are orange:

![MinimalHexSolid refined from 3 to 192 hexagons](image/three_hexagons.png)

Up close, a 2-way corner looks like a pair of pentagons, because its two cells share two sides in a
row. A 4-way corner looks like a small cross, and it's the only place where two hexagons can touch
at just a point. The alternative is a single cell in the same spot, with 4 or 8 sides:

![A 4-sided cell, a 2-way corner, an 8-sided cell, a 4-way corner](image/odd_spots.png)

From left to right: one 4-sided cell, a 2-way corner, one 8-sided cell, a 4-way corner.

So "entirely hexagons" is true by count, but anything that isn't a donut still has a few spots that
look slightly different. No method can remove them. What an approach decides is how many extra ones
there are, and where they go.

# From triangles to hexagons

![Two recipes, from triangles to hexagons](image/two_recipes.png)

There are two ways to turn a triangle mesh into cells. Every approach uses one of them.

- **One cell per vertex** (top). Draw a cell around every vertex. It gets as many sides as the
  vertex has edges. The orange vertex has five edges, so its cell has five sides.
- **One hexagon per dark triangle** (bottom). Color the triangles like a checkerboard. Every dark
  triangle takes a third of each of its three light neighbors, and that always makes a hexagon. It
  needs an even number of edges at every vertex. Half as many cells as edges meet there. The vertex
  in the middle has four edges, so it becomes a 2-way corner (between the orange cells).

Both have the same useful property. Splitting triangles into smaller ones only adds vertices with
six edges, so everything odd stays on the vertices of the coarse mesh that you started from. **Get a
coarse mesh right first, then split it as finely as you like.** Small cells that had to find their
own places got to only 81% to 85% hexagons.

# Shared architecture

```text
cage -> smooth shape -> small triangles -> cells -> relax -> paint -> draw
```

- **Cage to smooth shape**: any subdivision method. The cells ask it for two things: the position
  and normal at a place on a cage face, and the closest point on the surface to some other point.
- **Small triangles to cells**: one of the two recipes above.
- **Relax**: slide the cells along the surface until they're round and similar in size. Three pulls
  do that: toward the middle of the neighbors, toward equal size, and outward to any part of the
  shape that the skin doesn't reach yet. Without the last one, thin rims and fins got cut off. Relax
  a coarse skin of a few hundred cells first, then split it and relax a little more. On the 86
  cages, that took the typical roundness from 0.81 to 0.92 (1 is a regular hexagon) and the typical
  size range from 5.3x to 2.2x.
- **Paint**: one color per cell, and optionally one height per cell. A cell's address is something
  like "cage face 12, place (3, 7)", never a position in space. So paint doesn't care when vertices
  move.
- **Draw**: four triangles per hexagon, all in one flat color, with smooth normals from the shape.
  Or no hexagon geometry at all: draw the plain smooth mesh, and let the pixel shader work out which
  cell each pixel is in. Then cells can be much finer than the mesh. For one cell per vertex, it's
  the vertex with the largest barycentric weight.
- **Levels** (not tried): splitting once more gives four times as many cells, which start with the
  old colors. So you can paint big areas on a coarse level and details on a fine one, and draw a
  coarse level from far away. Levels can store height as well as color.

# Class 1: Quad base

## 1A. Cut each quad once (recommended)

![Terrain.blend: cage, hex skin, painted](image/terrain_cage.png)

![Whale2.blend: cage, hex skin, painted](image/whale_cage.png)

`Terrain.blend` and `Whale2.blend`: the cage, its skin, and the skin painted. Orange cells touch a
2-way corner and blue cells touch a corner where four or more cells meet. Every cell is a hexagon,
except along the border of `Terrain.blend`, where the open sheet cuts cells off.

You model the way you do now. The skin is computed:

1. If the cage has faces that aren't quads, subdivide once. Now everything is a quad.
2. Give every face loop an arrow that points across it, from one side of the loop to the other. Each
   edge that the loop passes through now has a low end and a high end.
3. Every quad then has exactly one lowest corner and, opposite it, one highest corner. Cut the quad
   between those two.
4. Put a triangular lattice on each half, with `3 * m` steps per side. Every third point is a hub
   and the rest are corners. That makes `3 * m * m` hexagons per quad.
5. Place the points on the smooth surface and relax them.

![Arrows on face loops, heights and cuts, hexagons](image/arrows.png)

The steps around a 3-way pole: one arrow color per face loop, then the corner heights and cuts, then
the hexagons for `m = 2`. The pole has become a 2-way corner (orange).

```text
for each quad:
  low  = the corner whose two edges both go up
  high = the opposite corner
  the half (low, middle 1, high) is of kind +1
  the half (low, high, middle 2) is of kind -1

for each lattice point (i, j, k) of a half, where i + j + k = 3 * m:
  it is a hub if kind * (j - k) mod 3 == 1, otherwise a corner
```

**Why the pattern always fits.** Two halves that share an edge always have opposite kinds, so they
agree on which points along that edge are hubs. And a hub never lands on a cage vertex, which is the
only place where the lattice can be irregular. So every cell gets six sides, whatever the arrows
are.

**Where the odd corners go.** Walk around a cage vertex and count how often its edges switch between
going up and going down:

```text
cells that meet at the vertex = its edges - switches / 2
```

A normal 4-way vertex with two switches gets three cells, which is an ordinary corner. A 3-way pole
gets two or three. So good arrows leave odd corners only at poles. That worked out for 66 of the 86
cages.

**Choosing the arrows.** Start with random arrows and keep every flip that removes odd corners. The
busiest cage had 43 loops and took 4 seconds in Python. Save the arrows with the cage, so that the
skin never changes by itself. Clicking a loop to flip its arrow would also make a nice manual
control, because it moves odd corners somewhere less visible.

- Good: loop cuts, extrusions, Blender and your existing files all keep working.
- Good: predictable. The same cage always gives the same cells, and paint stays put while you move
  vertices.
- Bad: cell size follows the cage. Evenly spaced loops give even cells.
- Bad: a face loop that winds around and crosses itself forces extra odd corners. A cage in
  `Squid1.blend` has 32 such crossings, and it needed 26 odd corners.

A simpler variant puts a hub on every cage vertex instead of a corner. It works with any number of
steps per side, but the odd spots become cells with the wrong number of sides (4 and 8 on `Whale2`).

## 1B. Free cells

![1A next to 1B on the same surface](image/free_cells.png)

Left: 1A. Right: 1B, where orange cells have five sides and blue cells have seven.

The cage only defines the shape. The cells arrange themselves on it at a spacing you choose:

```text
start from any skin, such as 1A
repeat about 10 times:
  split neighbors that are farther apart than 4/3 of the spacing
  merge neighbors that are closer than 4/5 of the spacing
  swap neighbors where that brings the cells involved closer to six neighbors each
  slide cells toward the middle of their neighbors, then back onto the surface
```

- Good: even cell size, no matter how the cage is built (1.9x here, against 4.2x for 1A).
- Bad: 5-sided and 7-sided cells everywhere. Running it longer levelled off at 85% hexagons here.
- Bad: every shape edit rebuilds cells, so paint has to be copied.

## 1C. Cells that follow strokes (not prototyped)

1B, plus a few strokes that say which way rows of cells should run. Fit a smooth field of six
directions between the strokes, then line the cells up with it. The odd cells gather at the few
points where the field has to twist, instead of being scattered around.

This is established research (see the references), and it's the upgrade if 1B isn't regular enough.
It's also the hardest thing on this page to build.

# Class 2: Triangle base

## 2A. Paint the vertices, not the triangles

![Two triangle cages, their skins, painted](image/triangle_cage.png)

Top: a cage that started as an icosahedron, with twelve 5-sided cells (orange). Bottom: a cage that
started as an octahedron, with only hexagons and six odd corners.

1. Model a triangle cage.
2. Put a lattice with `n` steps per side on every triangle, on the smooth surface.
3. Make every lattice point a hub.

A lattice point always has six neighbors, except on a cage vertex. So a cell can only be odd on a
cage vertex, and it has as many sides as that vertex has edges. You can see every odd cell in the
cage.

For 100% hexagons, use `3 * m` steps with corners on the cage vertices, as in 1A. That needs a cage
whose vertices all have an even number of edges. An octahedron is one, and it stays one when every
triangle is split into four.

- Good: the simplest approach here. No arrows and no cutting.
- Bad: triangle cages are harder to model with. There are no face loops, and it's hard to keep every
  vertex at six edges.
- Best for solids that start as a ball and are mostly pushed and pulled.

You can try it in Blender now: triangle cage, then `Worlds\Scripts\LoopSubdivision.py`, then the
*Dual Mesh* geometry node, which turns vertices into faces. The Dual Mesh part was checked in
Blender 5.2.6: an ico sphere with 2,562 vertices became 2,550 hexagons and 12 pentagons, and values
stored per vertex arrived on the matching faces.

## 2B. Sculpt and paint the same cells (not prototyped)

Refining a triangle skin keeps every old hub and adds new ones in between. So cells can exist at
several levels at once, and each level can store both color and height:

```text
position = smooth surface + normal * (heights of all levels, added up)
```

A coarse level is for hills and base colors, a fine level is for detail, and one brush does both
jobs. The same idea works on a 1A skin: doubling `m` keeps the old hubs too, as long as the `== 1`
in the hub rule switches to `== 2` and back with every doubling.

# Tried and dropped

- **Fixing only the badly sized cells of a 1A skin.** That already dropped it to 84% hexagons, so
  there's no useful middle ground between 1A and 1B.

# Suggested order

1. **1A as a Blender script** that turns the active cage into a skin with one paintable face per
   cell. It's the quickest way to see whether you like how this looks and paints on your own models.
2. **The skin format and a hexel brush** in your own editor. Every other approach reuses them.

# References

- [Instant Field-Aligned Meshes](https://vcg.isti.cnr.it/Publications/2015/JTPS15), the paper behind
  [Instant Meshes](https://github.com/wjakob/instant-meshes). Its 6-direction triangle mode,
  followed by a dual mesh, is an existing version of 1C.
- [Hexagonal Global Parameterization of Arbitrary
  Surfaces](https://web.engr.oregonstate.edu/~zhange/images/HexParam.pdf): covers a surface with an
  almost regular hexagon pattern, also relevant to 1C.
- [Blender's Dual Mesh
  node](https://docs.blender.org/manual/en/dev/modeling/geometry_nodes/mesh/operations/dual_mesh.html)
