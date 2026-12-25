# Hex skins

Ways to model smooth, closed solids whose skin is made of hexagon cells, so that terrain can be
painted like a 2D hexel grid. The approaches are grouped into four classes:

1. Catmark base
2. Loop base
3. A low-resolution cage that gets computed into hexagons
4. No constraints

Everything except 1C and 2B was prototyped far enough to make its picture and its numbers. The
prototypes were throwaway scripts and aren't in the repo.

# Short version

- **An entirely hexagon skin is possible for any closed solid.** The price is a few *odd corners*,
  where two or four cells meet instead of three. A solid without holes needs at least six of them. A
  donut needs none.
- **It works on the Catmark cages you already have.** Approach 1A gave 100% hexagons on all 86
  closed, single-piece subdivision cages in `Worlds\Blender\Models`. 65 of them have just the
  minimum six odd corners. It also works on `k-games-1\Blender\Terrain.blend`.
- **Loop has the jaggedness problem too, if you paint its triangles.** Paint its vertices instead:
  the area around a vertex is a hexagon.
- **Recommendation:** build 1A first, then add blocks (3B) or the hexel pillow (4A) as a faster way
  to start a solid. They all produce the same kind of skin, so painting and drawing only have to be
  built once.

| Approach                     | You edit         | Hexagons    | Sizes      | Paint   | Work   |
| ---------------------------- | ---------------- | ----------- | ---------- | ------- | ------ |
| 1A Cut each quad once        | Catmark cage     | 100%        | 2x to 8x   | stays   | medium |
| 1B Free cells                | Catmark cage     | 85%         | 1.9x       | copied  | medium |
| 1C Cells that follow strokes | Cage and strokes | not tested  | not tested | copied  | large  |
| 2A Paint the vertices        | Triangle cage    | 99% or 100% | 3.4x, 6.1x | stays   | small  |
| 2B Sculpt and paint cells    | Cage and brush   | same as 2A  | not tested | stays   | medium |
| 3A Plates                    | Big plates       | 99%         | 3.6x       | stays   | large  |
| 3B Blocks                    | Cubes            | 100%        | 1.6x       | copied  | small  |
| 3C Bend a ready-made skin    | Bending cage     | 100%        | 4.0x       | stays   | small  |
| 4A Hexel pillow              | 2D hexel drawing | 100%        | 2.6x       | stays   | small  |
| 4B Living clay               | Brushes          | 89%         | 1.7x       | carried | large  |
| 4C Blobs and cutters         | Simple solids    | 81%         | 2.0x       | copied  | medium |

- **Sizes**: how many times bigger the big cells are than the small ones (95th against 5th
  percentile of area). 1A was measured on six cages. The others come from one example each, so treat
  them as rough.
- **Paint**: what happens to paint when you move things. *Stays*: cells keep their identity.
  *Copied*: cells are rebuilt, and each one copies the nearest old cell. *Carried*: cells divide and
  pass their color on.
- **Work**: a guess at how much there is to build on top of the shared parts.

# Why hexagons paint better

![The same shapes painted on squares, triangles and hexagons](hex_skin_modeling/cells_compared.png)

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

![MinimalHexSolid refined from 3 to 192 hexagons](hex_skin_modeling/three_hexagons.png)

Up close, a 2-way corner looks like a pair of pentagons, because its two cells share two sides in a
row. A 4-way corner looks like a small cross, and it's the only place where two hexagons can touch
at just a point. The alternative is a single cell in the same spot, with 4 or 8 sides:

![A 4-sided cell, a 2-way corner, an 8-sided cell, a 4-way corner](hex_skin_modeling/odd_spots.png)

From left to right: one 4-sided cell, a 2-way corner, one 8-sided cell, a 4-way corner.

So "entirely hexagons" is true by count, but anything that isn't a donut still has a few spots that
look slightly different. No method can remove them. What an approach decides is how many extra ones
there are, and where they go.

# Shared architecture

```text
author -> shape -> cells -> relax -> paint -> draw
```

- **Author**: what you edit, such as a cage, blocks, a drawing or brush strokes.
- **Shape**: a smooth surface that can answer two questions: "what are the position and normal
  here?" and "what is the closest point on the surface to this one?"
- **Cells**: hub-and-corner triangles. Every cell has a hub in the middle, joined to its corners, so
  a hexagon is six triangles and every triangle belongs to exactly one cell.
- **Relax**: slide hubs and corners along the surface until the cells are round and similar in size.
- **Paint**: one color per cell, and optionally one height per cell. Brush, fill and pick work as in
  the 2D hexel editor, except that a cell's neighbors come from a list instead of from coordinates.
- **Draw**: one flat color per triangle, with smooth normals from the shape.

An approach only replaces the first three stages. Three rules hold for all of them:

- **Shape, cells and triangles have separate resolutions.** A coarse cage can carry fine cells. If
  outlines look angular, split the triangles further; the pieces still belong to the same cell.
- **Relax a coarse skin first, then refine it, and pull toward equal cell size.** On six cages, that
  took the average roundness (1 is a regular hexagon) from 0.56-0.84 to 0.87-0.94. The pull matters:
  with plain averaging of neighbors, cell sizes drifted 13x to 65x apart, and one donut collapsed.
  Starting too coarse is also risky. A few hundred cells worked, but 27 cells didn't.
- **Give cells an address that doesn't depend on positions**, such as "cage face 12, place 7". Then
  moving a vertex never disturbs paint. Only when the cage's structure changes do the new cells have
  to copy their color from the nearest old cell.

For Catmark, `k-games-1\Library\polygon-mesh` already covers part of the shape stage, including
`base_faces`, which says which cage face each small face came from.

# Class 1: Catmark base

## 1A. Cut each quad once (recommended)

![Terrain.blend: cage, hex skin, painted](hex_skin_modeling/terrain_cage.png)

![Whale2.blend: cage, hex skin, painted](hex_skin_modeling/whale_cage.png)

`Terrain.blend` and `Whale2.blend`: the cage, its skin, and the skin painted. Orange cells touch a
2-way corner and blue cells touch a corner where four or more cells meet. Every cell is a hexagon,
except along the border of `Terrain.blend`, where the open sheet cuts cells off.

You model the way you do now. The skin is computed:

1. If the cage has faces that aren't quads, do one Catmark step. Now everything is a quad.
2. Give every face loop an arrow that points across it, from one side of the loop to the other. Each
   edge that the loop passes through now has a low end and a high end.
3. Every quad then has exactly one lowest corner and, opposite it, one highest corner. Cut the quad
   between those two.
4. Put a triangular lattice on each half, with `3 * m` steps per side. Every third point is a hub
   and the rest are corners. That makes `3 * m * m` hexagons per quad.
5. Place the points on the Catmark limit surface and relax them.

![Arrows on face loops, heights and cuts, hexagons](hex_skin_modeling/arrows.png)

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

![1A next to 1B on the same surface](hex_skin_modeling/free_cells.png)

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

# Class 2: Loop base

## 2A. Paint the vertices, not the triangles

![Two triangle cages, their skins, painted](hex_skin_modeling/loop_cage.png)

Top: a cage that started as an icosahedron, with twelve 5-sided cells (orange). Bottom: a cage that
started as an octahedron, with only hexagons and six odd corners.

1. Model a triangle cage.
2. Put a lattice with `n` steps per side on every triangle, on the Loop limit surface.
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

Refining a Loop skin keeps every old hub and adds new ones in between. So cells can exist at several
levels at once, and each level can store both color and height:

```text
position = smooth surface + normal * (heights of all levels, added up)
```

A coarse level is for hills and base colors, a fine level is for detail, and one brush does both
jobs. The same idea works on a 1A skin: doubling `m` keeps the old hubs too, as long as the `== 1`
in the hub rule switches to `== 2` and back with every doubling.

# Class 3: low-resolution cage

## 3A. Plates

![30 plates, the skin they make, painted](hex_skin_modeling/plate_cage.png)

30 plates, the patch of cells that each one becomes, and the painted result. Dark cells have five
sides.

The cage is itself a very coarse hex skin, like a turtle shell: big plates, with three meeting at
every corner. You move, tilt and push plates.

1. Join the centers of neighboring plates. That gives a triangle cage.
2. Run 2A on it.

The editing tools all keep three plates at every corner:

- **Split** a plate, or **merge** two.
- **Slide**: two plates that touch let go of each other, and the plates on either side meet instead.
- **Grow**: shrink a plate and put a ring of new plates around it, to pull out a horn. Each ring
  turns into hexagons once the next one is added.

A hexagon plate makes only hexagons. Any other plate has exactly one odd cell, in its middle, with
the same number of sides as the plate.

- Good: the closest thing to modeling with hexagons directly.
- Bad: no existing tool has these operations, so you'd be building a small modeler.

## 3B. Blocks

![54 blocks, the all-hexagon skin, painted](hex_skin_modeling/block_cage.png)

54 blocks with a hole through them, the skin, and the painted result. Every cell is a hexagon.

Stack cubes. The outside of a stack of cubes is a quad cage, so 1A does the rest:

1. Keep a set of filled blocks.
2. Collect every face between a filled block and an empty one.
3. Refuse, or fill in, places where blocks touch only along an edge or at a corner. The surface
   would pinch there.
4. Run 1A.

- Good: caves, arches and holes are just missing blocks, and the result is always a closed solid.
- Good: all quads start the same size, which gave the most even cells of all (1.6x).
- Good: it's also a starting point. Turn the blocks into a normal cage and drag its vertices.
- Bad: shapes stay a bit boxy until you do that, and there are more odd corners (26 here).

## 3C. Bend a ready-made skin

![A painted ball and its cage, before and after bending](hex_skin_modeling/bent_ball.png)

The same 1,728 painted hexagons before and after moving an 18-point cage.

1. Keep a small library of finished skins, such as a ball (six odd corners) and a donut (none).
2. Put a coarse cage around one. Work out once how much each cage point pulls on each hub and corner
   (mean value coordinates do this well).
3. Moving a cage point moves the skin. Relax if cells get too stretched.

- Good: cells never change, so paint can never be lost, and the shape could even be animated.
- Good: Blender's *Mesh Deform* modifier does the same kind of thing, so it could be tried there
  first.
- Bad: it only bends and stretches. New holes aren't possible, and long horns stretch cells a lot.

# Class 4: no constraints

## 4A. Hexel pillow

![The drawing, the solid from above, the solid from below](hex_skin_modeling/pillow.png)

The drawing, then the solid from above and from below. Every cell is a hexagon.

1. Draw an outline in a normal 2D hexel editor, holes included.
2. Make a top sheet and a bottom sheet, and join them along the outline.
3. Inflate: the farther a cell is from the outline, the higher it goes. Top and bottom each get
   their own roundness, and a height brush can add hills.
4. Smooth the result.

Both sheets are pieces of a flat hex grid, so every cell is a hexagon. All the odd corners are on
the outline.

- Good: reuses the 2D editor as it is. The paint for a solid is two ordinary hexel pictures.
- Good: probably the fastest way from an idea to a floating island.
- Bad: only shapes you can draw from above. No caves that go in from the side.
- Bad: the outline is a visible seam, because the two sheets mirror each other there.

## 4B. Living clay

![A ball, sculpted by stretching cells, sculpted with dividing cells](hex_skin_modeling/clay.png)

A painted ball, then the same strokes twice: with cells that only stretch, and with cells that
divide.

Sculpt with brushes, and let the cells behave like living tissue:

1. A stroke moves the cells near the brush.
2. Near the brush, run the loop from 1B: cells that got too far apart divide, crowded ones merge.
3. A new cell takes its parent's color, so paint grows along with the shape.

- Good: feels like sculpting, cell size stays even, and paint survives everything.
- Bad: 89% hexagons, and there's no cage to go back to afterwards.
- Best as a finishing step after 3B or 4A.

## 4C. Blobs and cutters

![Blobs and cutters, the skin, painted](hex_skin_modeling/blobs.png)

Five blobs (tan) and two cutters (blue), the skin, and the painted result.

1. The solid is a list of simple solids. Blobs melt together, and cutters carve. Together they form
   a distance function: how far is this point from the surface?
2. Extract a rough surface, then run the loop from 1B, using the distance function to pull cells
   back onto the surface.

- Good: tunnels, craters and merged asteroids take one step each, and the result is always a closed
  solid. It's also easy to generate from code.
- Bad: 81% hexagons, and every edit rebuilds cells, so paint has to be copied.

# Tried and dropped

- **3D hexels.** Truncated octahedra fill space the way hexagons fill a plane, and any set of them
  has a clean closed surface. But only 54% of the cells were hexagons. The rest were squares.
- **Fixing only the badly sized cells of a 1A skin.** That already dropped it to 84% hexagons, so
  there's no useful middle ground between 1A and 1B.

# Suggested order

1. **1A as a Blender script** that turns the active cage into a skin with one paintable face per
   cell. It's the quickest way to see whether you like how this looks and paints on your own models.
2. **The skin format and a hexel brush** in your own editor. Every other approach reuses them.
3. **3B or 4A** for starting asteroids, depending on whether you'd rather stack or draw. 3B can make
   caves. 4A is quicker and reuses the 2D editor.
4. **4B** if you miss sculpting freely.

# References

- [Instant Field-Aligned Meshes](https://vcg.isti.cnr.it/Publications/2015/JTPS15), the paper behind
  [Instant Meshes](https://github.com/wjakob/instant-meshes). Its 6-direction triangle mode,
  followed by a dual mesh, is an existing version of 1C.
- [Hexagonal Global Parameterization of Arbitrary
  Surfaces](https://web.engr.oregonstate.edu/~zhange/images/HexParam.pdf): covers a surface with an
  almost regular hexagon pattern, also relevant to 1C.
- [A corner-cutting scheme for hexagonal subdivision
  surfaces](https://documentserver.uhasselt.be/handle/1942/4298): smooths a hexagon mesh directly.
  An alternative to going through Loop in 3A.
- [Blender's Dual Mesh
  node](https://docs.blender.org/manual/en/dev/modeling/geometry_nodes/mesh/operations/dual_mesh.html)
