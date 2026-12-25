# Hextopo

This document describes ways to model smooth surfaces and closed solids whose topology is made of
hexagon cells, so that terrain can be painted like a 2D hexel grid. There are two classes, by what
you model with:

1. A quad subdivision surface
2. A triangle subdivision surface

Nothing here depends on one particular subdivision method. The cells only need a smooth surface that
was made from a cage.

Every approach was tried with throwaway scripts, which aren't in the repo. The test models were the
86 closed, single-piece subdivision cages in `Worlds\Blender\Models`, and 12 closed triangle meshes
from `Worlds`, `ZoomTracks` and `k-games-1`. Ideas that weren't tried say so.

# Short version

- **Both bases can give a topology of hexagons only.** The price is a few *odd corners*, where two
  or four cells meet instead of three. Typical models have 6 to 20 of them.
- **1A turns the quad cages you already have into hexagons.** It worked on all 86 test cages and on
  `k-games-1\Blender\Terrain.blend`, and it ran live in Blender behind a *Subdivision Surface*
  modifier.
- **2B is for sculpting.** Its triangle cage is a checkerboard, and every edit keeps it one. Edits
  stay local, and paint stays where it is.
- **The two connect.** A quad cage can become a checkerboard cage at any time. Its hexagons and
  their paint can carry over, and the shape barely changes.
- **Recommendation:** build 1A first, then 2B.

| Approach                      | You edit      | Hexagons      | Sizes       | Paint     | Work   |
| ----------------------------- | ------------- | ------------- | ----------- | --------- | ------ |
| 1A One hexagon per small quad | Quad cage     | 100%          | 2.2x (7.0x) | stays     | medium |
| 1B Hidden cage                | Quad cage     | 98.5% or 100% | 1.3x-2.1x   | copied    | medium |
| 2A One cell per vertex        | Triangle cage | 99.5%         | 1.5x (2.6x) | stays     | small  |
| 2B Checkerboard cage          | Triangle cage | 100%          | 1.6x (2.3x) | stays     | large  |
| 2C Self-repairing cage        | Triangle cage | 98.9%         | 2.3x        | 90% stays | large  |

- **Hexagons**: the share of cells with six sides, at about 1,000 to 2,000 cells. More cells bring
  it closer to 100%, because splitting only adds hexagons.
- **Sizes**: how many times bigger the big cells are than the small ones (95th against 5th
  percentile of area) on a typical test model. In brackets: the same for a difficult one, which only
  one in ten models exceeded. 2C is a single example.
- **Paint**: what happens to paint when you edit. *Stays*: cells keep their address and their color.
  *Copied*: cells are rebuilt, and each one copies the nearest old cell. The 90% are per brush
  stroke, on average.
- **Work**: a guess at how much there is to build on top of the shared parts. The large ones need a
  sculpting tool.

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

# Can a topology be entirely hexagons?

Yes. One rule decides what's possible. For any closed topology, add up:

- `6 - sides` for every cell
- `6 - 2 * cells` for every corner, where `cells` is how many cells meet there

The total is always `12 * (1 - holes)`, no matter how many cells there are. An ordinary corner joins
three cells and adds 0, so:

- If every corner is ordinary, a solid without holes needs twelve pentagons, like a soccer ball.
- A corner that joins only two cells adds 2. Six of those cover the 12, and then every cell can be a
  hexagon.
- A donut's total is 0, so it can be perfect. Every further hole takes six corners that join four
  cells (-2 each).

A ball shows how that works out. It can be made of six hexagons, and refining them gives 24, 96 and
384 hexagons. There are always the same six odd corners. Cells that touch one are orange:

![A ball made of 6, 24, 96 and 384 hexagons](image/ball_of_hexagons.png)

(`k-games-1\Blender\MinimalHexSolid.blend` even gets by with three hexagons, and also has six odd
corners.)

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

So an approach comes down to two choices:

| Where the coarse mesh comes from | One cell per vertex | One hexagon per dark triangle |
| -------------------------------- | ------------------- | ----------------------------- |
| The cage that you model          | 2A, 2C              | 1A, 2B                        |
| A hidden cage from the program   | 1B                  | 1B                            |

# Shared architecture

```text
cage -> smooth shape -> small triangles -> cells -> relax -> paint -> draw
```

- **Cage to smooth shape**: any subdivision method. The cells ask it for two things: the position
  and normal at a place on a cage face, and the closest point on the surface to some other point.
  For quads, `k-games-1\Library\polygon-mesh` already does part of this, including `base_faces`,
  which says which cage face each small face came from.
- **Small triangles to cells**: one of the two recipes above.
- **Relax**: slide the cells along the surface until they're round and similar in size. Three pulls
  do that: toward the middle of the neighbors, toward equal size, and outward to any part of the
  shape that the topology doesn't reach yet. Without the last one, thin rims and fins got cut off.
  Relax a coarse topology of a few hundred cells first, then split it and relax a little more. On
  the 86 cages, that took the typical roundness from 0.81 to 0.92 (1 is a regular hexagon) and the
  typical size range from 5.3x to 2.2x.
- **Paint**: one number per cell. The next chapter is about that.
- **Draw**: four triangles per hexagon, all in one flat color, with smooth normals from the shape.
  Or no hexagon geometry at all: draw the plain smooth mesh, and let the pixel shader work out which
  cell each pixel is in. Then cells can be much finer than the mesh. For 1A, that lookup found the
  right cell at all 20,000 tested places.

Little has to be saved. Everything else is computed again when something changes:

| Saved   | What it is                                                                     |
| ------- | ------------------------------------------------------------------------------ |
| Cage    | What you model                                                                 |
| Pattern | What decides where cells go: arrows and rows, a hidden cage, or a list of cuts |
| Paint   | One number per cell, sorted by cage face                                       |
| Palette | The colors                                                                     |
| Canvas  | Where each part of the flat picture lies                                       |

The pattern is saved so that the topology never changes by itself.

# Painting

Every cell stores one number, its color's place in a palette, like an indexed sprite in Aseprite.
Changing a palette color recolors the whole model. Layers and animation frames are just more lists
of numbers.

You can paint on the model, or on a flat canvas. Both change the same numbers, so you can switch at
any time.

## On the model

![Pencil, line, stripe, paint bucket, symmetry and custom brush on a mug](image/painting_tools.png)

Top: pencil in two sizes, lines, stripes. Bottom: paint bucket, symmetry, custom brush. The dots,
arrows and curves show what the pointer did.

The tools need only three things from the topology: the cell under the pointer, the cells around a
cell in order, and the corners of a cell. Every approach has those, so one set of tools is enough.
The terrain editor in `k-games-1\Program\veehiicuul` already has the most important ones for a flat
hexel grid.

| Tool            | What it does on the model                                                |
| --------------- | ------------------------------------------------------------------------ |
| Pencil          | Paints the shortest row of cells between two pointer positions           |
| Brush size      | Adds all cells that are up to one, two or more steps away                |
| Line            | The same as one long pencil step                                         |
| Paint bucket    | Spreads through shared sides for as long as the color stays the same     |
| Symmetry        | Runs the same tool a second time, at the mirrored place on the model     |
| Custom brush    | Stamps a pattern onto the cells around the pointer, as if they were flat |
| Stripe (new)    | Paints a whole row of cells that runs around the model, with one click   |
| Base coat (new) | Paints all cells that face up, or that lie above some height             |

- **Stripes** need a rule for what "straight on" means. In 1A, a stripe is a row of small quads,
  like a face loop in Blender. It always closes, and it stays in one face loop of the cage. In class
  2, it goes through every hexagon from one side to the opposite side. Around a limb, that closes
  after one turn. With any approach, you can also cut the model with a plane, and paint every cell
  that the plane crosses.
- **Symmetry** has to mirror the pointer, not the cells. In 1A and 2B, the hexagons on the two sides
  aren't exact mirror images, so copying paint from cell to cell tears thin lines apart.
- **Show colors without light** while you paint, as MeshModeler can. Otherwise, one palette color
  looks different on every side of the model.

In tests on 89 models, every line was an unbroken shortest row, and all 8,098 stripes closed. 120
mirrored strokes came out as whole as the originals.

## On a flat canvas

![A painted flyer, and its flat canvas](image/flat_canvas.png)

The same flyer from two sides, and its canvas. Every pixel is one hexagon. The mirror line runs
through the middle.

If all cells are hexagons, as in 1A and 2B, they fit into a picture with one pixel per cell.
Aseprite can paint that picture:

1. Every cage quad is a block of pixels. In 2B, a dark and a light triangle share a block.
2. Put blocks next to each other where they're neighbors on the model and their pixels line up.
3. Leave a gap of at least one pixel everywhere else. So whatever touches on the canvas also touches
   on the model, and the paint bucket can't leak to a wrong place.
4. Save the picture, paint it in Aseprite, and reload it.

That's good for stripes, panels and big areas. Round things are easier on the model: a pixel has
four sides and a hexagon has six, so the round flowers on the wings look slanted on the canvas. An
area that crosses a gap needs one click with the paint bucket on each side.

If the cage is mirrored, the canvas is too. So Aseprite's own symmetry works.

This was tested on 105 models. Every cell had its own pixel, and no two pixels touched that aren't
neighbors on the model. Usually, only about one in ten neighbors in a row ended up on two sides of a
gap. All 28 mirrored models got an exactly mirrored canvas.

Three ideas that weren't tried:

- When the model changes, keep the old blocks where they are, and put new ones into free space. Then
  the layers and frames of an Aseprite file stay valid.
- Save a second picture with the model's light and its cage edges, to use as a guide layer.
- Start coarse and refine later. Doubling all rows turns every cell into four with the same color.
  On the canvas, that's the same picture at 200%.

2A has some cells that aren't hexagons, so it unfolds onto a hexel grid instead. Its chapter has a
picture.

## When the model changes

![A painted rock, the same rock with a chimney, and the chimney painted](image/paint_stays.png)

First the rock was painted. Then one quad on its top was extruded three times, and the new cells
(pale blue) started without paint. Then those were painted too. All 2,632 old cells kept their
color.

That works because a cell's address is something like "cage face 12, place (3, 7)", and never a
position in space. So paint doesn't care when vertices move, and an edit only touches the cage faces
that it changes.

## Where to paint

Two ways can start from what you already have. Both were tested without opening a window:

- **Blender and Aseprite**, for 1A. Model in Blender as usual. *Geometry Nodes* make the hexagons,
  and look up the color of each one on the canvas. Paint the canvas in Aseprite, save it as PNG, and
  reload the image in Blender. On four models, all 12,064 hexagons got the color of their own pixel,
  also after painting again and after moving cage vertices.
- **MeshModeler**, for finished topologies of any approach. They're ordinary meshes with one face
  per cell. `k-games-1\Library\polygon-mesh` loaded five painted ones, and found the right cell for
  all 11,294 test clicks. So the *Paint* tool should already color single cells, with up to 16
  paints. The other tools, and a cage that stays editable, would have to be added.

# Class 1: Quad base

## 1A. One hexagon per small quad (recommended)

![Cage, hexagons and paint, for a flyer and for a rock with a tunnel](image/quad_cages.png)

The cage, its hexagons, and the painted model. Orange cells touch a 2-way corner, and blue cells
touch a corner where four or more cells meet. All cells are hexagons: 2,964 on the flyer, and 2,632
on the rock.

You model the way you do now. The topology is computed:

1. If the cage has faces that aren't quads, subdivide once. Now everything is a quad.
2. Give every face loop an arrow that points across it.
3. In every quad, both arrows now point away from one corner and toward the opposite one. Those are
   its low corner and its high corner.
4. Subdivide. Every face loop can have its own number of rows.
5. Cut every small quad from low to high. Looking up along the cut, the right half is dark and the
   left half is light.
6. Every dark half takes a third of each of its three light neighbors. That makes one hexagon per
   small quad.
7. Relax.

![Arrows, heights and cuts, dark and light halves, hexagons](image/arrows.png)

The steps around a 3-way pole: one arrow color per face loop, then the heights of the corners and
the cuts, then the halves with three rows per face loop, then the hexagons. The pole has become a
2-way corner (orange).

**Why it always fits.** Follow any side of a small quad upward: the half on its left is always dark,
and the half on its right is always light. So two halves that share a side never have the same
color, no matter where the arrows point.

**Where the odd corners go.** Walk around a cage vertex and count how often its edges switch between
going up and going down:

```text
cells that meet at the vertex = its edges - switches / 2
```

A normal 4-way vertex with two switches gets three cells, which is an ordinary corner. A 3-way pole
gets two or three. So good arrows leave odd corners only at poles. 65 of the 84 test cages without a
hole got down to the minimum of six, and both donuts got down to none.

**Choosing the arrows.** With up to 13 face loops, try every combination. With more, start from
random arrows and keep every flip that removes odd corners. Flipping an arrow by hand would make a
nice control, because it moves odd corners somewhere less visible.

### Paint is one small picture per cage quad

![Four small pictures, and the hexagons they turn into](image/paint_pictures.png)

Four neighboring cage quads: their pictures, and the hexagons that they turn into. The flat canvas
is all of these pictures in one.

Pixel `(i, j)` is the hexagon of small quad `(i, j)`. Both count from the low corner. Looking toward
the high corner, `i` runs along the right side and `j` along the left side. The pixel's neighbors
are `(i + 1, j)`, `(i, j + 1)`, `(i + 1, j + 1)` and the same three with a minus. Those are ordinary
2D hexel coordinates.

In a file, count from a corner that never changes instead. Then a picture doesn't turn around when
an arrow does.

| Edit                 | What happens to the paint                                                |
| -------------------- | ------------------------------------------------------------------------ |
| Move vertices        | Nothing                                                                  |
| Loop cut             | Nothing, if the two new face loops share the old rows between them       |
| Extrude              | Every old picture stays. The new side quads start blank                  |
| Flip an arrow        | Colors stay, but the loop's hexagons shift by less than a cell           |
| Double a loop's rows | Every pixel becomes two pixels                                           |
| Join two face loops  | They need the same arrow and rows, so one may have to change (not tried) |

This held on the test cages: 172 random loop cuts left every hexagon exactly where it was, and in
258 random extrusions every old face loop kept its arrow. An extrusion usually added four to six odd
corners.

### Live in Blender

The arrows fit into one number per face corner: 0 at the low corner, 1 at the two middle ones, 2 at
the high one. The *Subdivision Surface* modifier spreads that number over the small quads, so a
*Geometry Nodes* modifier after it can find every low corner and build the hexagons. The canvas
works the same way: each face corner also stores its place on the canvas, so every small quad can
look up its pixel.

In tests without a window, the nodes made the same hexagons as the script on all 86 cages. Creases
worked too, and so did a *Mirror* modifier that made half of the cage. 77,824 hexagons took about 20
milliseconds. A rough version of the relaxing also ran as nodes. Only choosing the arrows and laying
out the canvas need a script, and only after the cage's faces have changed.

The modifier gives every face loop the same number of rows, so cell sizes can't be evened out per
face loop there.

### Mirrored models

Mirrored face loops can always get mirrored arrows, as long as an edge loop runs along the mirror
line. Even then, mirrored hexagons differ a little in outline, because dark and light trade places.

For an exact mirror image, put the hexagons around small vertices instead: around every one whose
height is 1, 4, 7 and so on, with the rows of every face loop in multiples of three. All 55 mirrored
test cages came out exactly mirrored that way, usually with eight odd corners instead of six. 23 of
them needed a loop cut down the middle first. A flat canvas for that version wasn't tried.

### Good and bad

- Good: loop cuts, extrusions, *Mirror*, creases and your existing files all keep working.
- Good: the same cage always gives the same cells, and paint is almost impossible to lose.
- Good: stripes follow the cage's face loops, so you can plan them while you model.
- Good: open surfaces work too, such as the one in `Terrain.blend`. Only their border looks
  different: some cells are cut flat there, and in other places the edge turns into a zigzag.
- Bad: cell size follows the cage. Evenly spaced face loops give even cells. On one in ten test
  cages, the big cells were more than 7 times as big as the small ones.
- Bad: relaxing slides cells one to three cells away from their place in the quad. The picture still
  belongs to the right cells, but it no longer lines up exactly with the cage quad.
- Bad: a face loop that winds around and crosses itself forces extra odd corners. A cage in
  `Squid1.blend` has 32 such crossings, and it needed 26 odd corners.

## 1B. Hidden cage

![Cage, hidden cage, paint, cell sizes with 1A and 1B, a bent mast](image/hidden_cage.png)

An island with a mast. Top: the cage, the hidden cage, and the painted cells. Bottom: cell sizes
with 1A, then with 1B (blue cells are small, orange ones are big), and the painted cells after the
mast was bent.

Your cage only makes the shape. The cells come from a second, coarse cage, which the program lays
over the finished shape and which you never see. All its faces are about the same size, so the cells
are too. On the island, the big cells are 1.7 times as big as the small ones, and 2.5 times with 1A.

1. Make the smooth shape from your cage.
2. Lay a hidden cage over it, as coarse as the shape allows. That's usually 50 to 200 faces.
3. Make cells from the hidden cage, with either of the two recipes, and relax them.
4. Check that the topology reaches every part of the shape. If it misses something by more than a
   cell, try a finer hidden cage.
5. Attach the cells to your cage: remember for every corner of a cell which cage face it's on, and
   where in that face.

Because of step 5, you can move cage vertices and the painted cells come along. They only relax a
little. Adding or removing cage faces needs new cells, so make that a button. Each new cell takes
the color of the nearest old one.

There are three kinds of hidden cage. The brackets show a difficult model, which only one in ten
exceeded:

| Hidden cage                               | Worked on | Hexagons | Odd spots | Sizes       |
| ----------------------------------------- | --------- | -------- | --------- | ----------- |
| Automatic quads, then as in 1A            | 83 of 86  | 100%     | 8 (12)    | 2.1x (6.2x) |
| Settled triangles, repaired as in 2B      | 85 of 86  | 100%     | 18 (64)   | 1.8x (2.0x) |
| Settled triangles, one cell per vertex    | 85 of 86  | 98.5%    | 22 (43)   | 1.3x (1.6x) |
| None, 1A on your own cage, for comparison | 86 of 86  | 100%     | 6 (18)    | 2.2x (7.0x) |

- **Automatic quads** came from the QuadriFlow remesher that's built into Blender. A few sizes were
  tried per model, and the cage with the fewest odd corners won.
- **Settled triangles** start as the smooth shape's own small triangles. Merge short edges, split
  long ones, swap edges wherever that brings vertices closer to six edges, and slide the vertices,
  until 50 to 100 vertices are left. Then either use one cell per vertex, or repair them into a
  checkerboard and use one hexagon per small dark triangle. The island uses the second way.

Good and bad:

- Good: the most even and roundest cells, no matter how the cage is built.
- Good: works on any shape, so also on triangle cages.
- Bad: every rebuild copies the paint to new cells, which can roughen the borders between colors.
- Bad: rows of cells don't follow the cage's face loops. The rings on the mast were painted by
  cutting it with planes.
- Bad: thin parts are hard. Depending on the kind, two to eight models kept a spot that the topology
  missed by more than a cell. With 1A, only one did.

# Class 2: Triangle base

## 2A. One cell per vertex

![A triangle cage, its cells, painted](image/triangle_cage.png)

A cage with 42 vertices, its cells, and the painted model. Twelve of the vertices have five edges,
so twelve cells have five sides (orange). Here, each of them became the middle of a flower.

1. Model a triangle cage.
2. Split every triangle into `n * n` small ones on the smooth surface.
3. Draw a cell around every small vertex, and relax.

A cell can only be odd on a cage vertex, and it has as many sides as that vertex has edges. So you
can see every odd cell in the cage before there are any cells. The 12 triangle meshes gave 98.1% to
99.8% hexagons, with 4 to 12 odd cells each.

Paint is one small triangular picture per cage triangle. Cells on a cage edge or a cage vertex are
shared, so they're stored with the edge or the vertex. An edit only touches the pictures of the
triangles that it changes.

![The painted rock from two sides, and its net](image/triangle_net.png)

The same rock from two sides, and its flat net. A 2D hexel editor can paint it, such as the terrain
editor in `k-games-1\Program\veehiicuul`. Cells on a cut edge show up on both sides of the cut:
1,442 cells take 1,604 hexels here.

- Good: the simplest approach. It takes any triangle cage as it is.
- Good: a mirrored cage gives exactly mirrored cells.
- Bad: not entirely hexagons. Vertices with three or four edges even turn into cells with three or
  four sides, which stand out. Aim for five to seven.
- Bad: no pixel canvas for Aseprite.

You can try it in Blender now: triangle cage, then `Worlds\Scripts\LoopSubdivision.py`, then the
*Dual Mesh* geometry node, which turns vertices into faces. In a test, an ico sphere with 2,562
vertices became 2,550 hexagons and 12 pentagons, and values stored per vertex arrived on the
matching faces.

## 2B. Checkerboard cage (recommended for sculpting)

![A ball becomes a body with a horn and an arch](image/checker_cage.png)

A ball that got a horn, then an arch, then a dent and a bump. Triangles that are new since the
previous picture are orange. The painted topologies below have hexagons only. The last one has 5,328
of them, and 22 odd corners.

In this cage, every triangle is either dark or light, and neighbors always differ. That's all it
takes for a topology of hexagons only:

1. Model a cage that's a checkerboard.
2. Split every triangle into `n * n` small ones on the smooth surface. Inside a dark triangle, the
   small ones that point the same way are dark. Inside a light one, they're light.
3. Every small dark triangle becomes a hexagon. Relax.

**Where the cage comes from:**

- An octahedron is a checkerboard, and it stays one when you split all its triangles. That's how the
  ball was made.
- Any quad cage with the arrows from 1A: split every quad in four, then cut each one from its low to
  its high corner. All 86 test cages kept their odd corners. If all face loops have the same, even
  number of rows, the hexagons and their paint carry over one to one. The surface moves a little,
  because triangles are smoothed differently than quads: by at most a tenth of a cell on a typical
  model, and a third on the worst. Without the split, it's half a cell.
- Any other closed triangle cage, after cutting a few edges in two. This worked on all 12 triangle
  meshes, and on 11 made-up ones with holes. More on that below.

**Edits have to keep the checkerboard**, and they can do that on the spot:

| Edit                   | What the tool does                                                  |
| ---------------------- | ------------------------------------------------------------------- |
| Move vertices          | Nothing special                                                     |
| Extrude or inset       | Cuts each new side quad the way that the color next to it asks for  |
| Pull with a brush      | Moves vertices, and insets a ring wherever triangles got too long   |
| Make an arch or tunnel | Removes two patches, and joins their borders so that the colors fit |
| Split an area          | Splits its triangles into four, and puts a special ring around them |
| Anything else          | Repairs the checkerboard by cutting edges                           |

![Insetting a patch, and cutting an edge between two odd vertices](image/keep_checkerboard.png)

Left: an inset. The new triangle next to an old one gets the opposite color, and that decides how
the side quad is cut. Right: a repair. The orange vertices have five edges each. Cutting the edge
between them gives both a sixth one, and the checkerboard is back.

```text
extrude or inset a patch:
  give the patch its own copy of its border
  for every border edge, with the patch on its left:
    look at the triangle on the edge's right
    dark:  cut the side quad from the edge's start to the copy of its end
    light: cut it from the edge's end to the copy of its start
  (or swap dark and light for the whole border, if that gives fewer odd corners)

repair, while there are vertices with an odd number of edges:
  walk from one of them to another. Every step crosses the far edge of a triangle,
    and ends on the vertex behind it
  cut every edge that the walk crossed in two
```

Every cut gives the vertices on both sides of the edge one more edge. So both ends of the walk
become even, and everything in between stays even. If the model has a hole, that isn't always
enough. When the colors still don't fit, try other walks.

**Paint** is one small triangular picture per cage triangle. A dark triangle has `n * (n + 1) / 2`
hexagons, a light one has `n * (n - 1) / 2`, and none is shared. Together they fit into one `n * n`
square, which is exactly the picture of a quad in 1A. So 1A and 2B can share one format and one
brush.

**What the tests showed:**

- After about 1,000 random edits, on balls and on the 86 quad cages, every cage was still a
  checkerboard. Old triangles kept their color and their address. The edited quad cages gave 84,000
  cells, all of them hexagons.
- An extrusion usually adds four to six odd corners. Making a horn longer usually adds none.
- Eight brush strokes on a ball gave 18 odd corners. The same strokes gave 71 odd cells with 2C.
  After relaxing, the size range was 1.6x.
- Repairing the 12 triangle meshes left 6 to 12 odd corners on the eight small ones, and 20 to 78 on
  the four dense ones.

Good and bad:

- Good: hexagons only, and edits stay local.
- Good: sculpting and painting can take turns. Extruding, insetting and pulling never touch an old
  cell.
- Good: exact mirror images work like in 1A.
- Bad: it needs its own editing tools. Blender's *Extrude* leaves quads on the sides, so a script
  would have to cut those.
- Bad: cell size follows the cage's triangles, because all of them get the same number of rows.
- Bad: the brush can't tidy up yet. Taking a ring out again works exactly, but deciding when to do
  it doesn't: when a horn was pushed back in, most of its rings stayed.

## 2C. Self-repairing cage

![A ball, sculpted and painted in turns](image/sculpted_cage.png)

The cage and its painted topology at the start, and after three, five and eight strokes. Triangles
that changed since the previous picture are orange. The white and blue tips and the rings were
painted between strokes.

This is 2A with a brush. The program keeps the triangles even all by itself, and doesn't care about
a checkerboard:

```text
a stroke moves the cage vertices under the brush
near the stroke, repeat a few times:
  split edges that are longer than 1.4 times the normal length
  merge edges that are shorter than 0.6 times the normal length
  swap edges where that brings vertices closer to six edges
  slide vertices toward the middle of their neighbors
make cells as in 2A
cells whose triangles didn't change keep their paint
new cells copy the color of the nearest cell from before the repair
```

In the example, a stroke left 90% of the cells untouched on average, and 81% at worst. After all
eight strokes, 98.9% of the 6,252 cells were hexagons. The size range was 2.3x, without any
relaxing.

- Good: it copes with any stroke, also with ones that squash triangles.
- Bad: odd cells add up, from 12 at the start to 71 after eight strokes. The repair from 2B can turn
  the result into hexagons only, but here that left 98 odd corners.
- Bad: the cage stops being something you'd want to edit by hand.

A stroke can start from any closed cage. For a quad cage, cut every quad in two first.

# Which base?

|                      | Quads                               | Triangles                       |
| -------------------- | ----------------------------------- | ------------------------------- |
| An edit changes      | Whole face loops                    | Only the spot that you edit     |
| Feels like           | The modeling you already do         | Sculpting                       |
| Tools                | Blender's own, plus one script      | Your own brush and *Extrude*    |
| Cell size            | Can be set per face loop            | Follows the cage's triangles    |
| Best for             | Planned shapes, such as veehiicuuls | Lumpy shapes, such as asteroids |
| Closed models so far | 86                                  | 12, and most of them are tests  |

Both can give hexagons only, and for the same reason: once everything is cut into triangles, every
vertex has an even number of edges. With quads, the arrows take care of that, but new rows always
run through whole face loops. With triangles, every edit has to take care of it, but it can do that
on the spot.

You don't have to pick one for good. Start with quads, and turn the cage into a checkerboard when
you'd rather sculpt. The way back isn't as clean: 1B can only lay a new hidden cage over the
finished shape.

# Tried and dropped

- **Small cells that find their own places**, without a coarse mesh first: 81% to 85% hexagons.
- **Automatic quads at full resolution**: 156 to 618 odd corners with about 2,000 quads.
- **One cell per vertex on a quad cage**, with every quad cut the best way: 98.3% to 99.3% hexagons
  on four models. 1A isn't harder, and gives 100%.
- **Zigzag rows in 1A**: letting the arrows of small rows alternate should make rows of hexagons
  follow the face loops. It added 16 to 48 odd corners, and the cells barely got rounder.
- **Triangles in pairs**: pair up all triangles into quads, then use 1A. It gave hexagons only, but
  dense meshes got 56 to 283 odd corners, and on tiny ones some hexagons touched themselves. The
  repair in 2B does better on both.
- **Relaxing toward one edge length** instead of toward equal size: triangles folded over.

# Suggested order

1. **1A in Blender**: a script that chooses the arrows, and the geometry nodes that build the
   hexagons. It's the quickest way to see your own models as hexagons.
2. **The topology format and a hexel brush** in your own editor. 1A and 2B can share both.
3. **2B**, the brush first. It can start from a ball or from any model that you made for 1A.
4. **1B**, as a button for finished models whose cells are too uneven.

2A and 2C are the fallback if the tools for 2B turn out to be too much work.

# References

- [QuadriFlow](https://stanford.edu/~jingweih/papers/quadriflow/), the automatic quads in 1B. It's
  built into [Blender's
  remesher](https://docs.blender.org/manual/en/latest/modeling/meshes/retopology.html).
- [Instant Field-Aligned Meshes](https://vcg.isti.cnr.it/Publications/2015/JTPS15), the paper behind
  [Instant Meshes](https://github.com/wjakob/instant-meshes). It makes quad or triangle meshes whose
  rows follow the shape, or strokes that you draw. Another source of hidden cages for 1B.
- [Reconfiguration of colorings in triangulations of the sphere](https://arxiv.org/abs/2210.17105).
  Section 2 has the rule behind 2B: without holes, if every vertex has an even number of edges,
  three colors are enough for the vertices. Dark triangles have those colors in one order, and light
  ones in the other.
- [Balanced subdivisions and flips on surfaces](https://arxiv.org/abs/1701.08060): three local edits
  that turn any balanced mesh into any other one for the same kind of surface. Balanced means that
  three colors are enough for the vertices. A starting point for a brush that tidies up in 2B.
- [Hexagonal Global Parameterization of Arbitrary
  Surfaces](https://web.engr.oregonstate.edu/~zhange/images/HexParam.pdf): covers a surface with an
  almost regular hexagon pattern.
- [Blender's Dual Mesh
  node](https://docs.blender.org/manual/en/dev/modeling/geometry_nodes/mesh/operations/dual_mesh.html),
  for 2A.
