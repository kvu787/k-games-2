# Hextopo

This document describes ways to model smooth surfaces and closed solids whose topology is made of
hexagon cells, so that terrain can be painted like a 2D hexel grid. There are two classes, by what
you model with:

1. A cage of mostly quads
2. A cage of mostly triangles

In both, the simple cage is the only shape that you ever edit. The program computes the smooth shape
and its cells from it, while you work.

Everything was tried in a throwaway engine, which isn't in the repo. It never opened a window. So
the times cover the computing, not the drawing, and nobody has used the tools by hand yet. The
models in the pictures were made up for this document. The numbers also cover 86 closed quad cages
from `Worlds\Blender\Models`, and 12 closed triangle meshes from `Worlds`, `ZoomTracks` and
`k-games-1`. Ideas that weren't tried say so.

# Short version

![One session: model, paint, refine, paint, change the shape, paint](image/session.png)

One session with one model. Top: a ball of triangles, then an arm, a crater and a tunnel, then big
areas painted with big cells. Bottom: cells half as wide, with details, then the arm bent over and a
second one pulled out (orange vertices), then the new part painted.

- **One editor for everything.** Model, paint and change the cell size in any order, at any time.
  Nothing is ever converted or baked.
- **It's realtime.** While you drag a vertex, the shape and all cells are computed again in every
  frame. With about 13,000 cells, that usually takes 5 to 12 milliseconds on one CPU core.
- **Paint stays.** It belongs to places on the cage. So it survives moving, extruding, cutting and
  other cell sizes. Where cells have to change, the old ones vote for the new colors.
- **Four approaches share one engine.** They only differ in how they divide the shape into cells. So
  one editor can offer them all, and you can switch while you work.

These are the approaches:

- **1A. One hexagon per small quad.** Divides your quads into small ones, and turns each of those
  into a hexagon.
- **1B. Hidden cage.** Lays its own cage of even triangles over the smooth shape, and makes the
  cells from that. It takes quads, triangles, or both.
- **2A. One cell per vertex.** Divides your triangles into small ones, and draws a cell around every
  corner of those.
- **2B. Checkerboard cage.** Colors the small triangles dark and light, and makes a hexagon from
  every dark one.

**Recommendation: quads first, with 1A.** Every cell is a hexagon, a loop cut keeps all cells and
their colors, stripes follow the face loops, and your existing quad cages work. Then add triangles,
with 2A. That's a small step, and its cells are a bit rounder.

| Approach                      | Your cage | Hexagons | Cell sizes  | Roundness   | Per frame |
| ----------------------------- | --------- | -------- | ----------- | ----------- | --------- |
| 1A One hexagon per small quad | Quads     | 100%     | 2.7x (7.4x) | 0.90 (0.80) | 5-7 ms    |
| 1B Hidden cage                | Either    | 98.8%    | 1.7x (4.5x) | 0.98 (0.93) | 7-20 ms   |
| 2A One cell per vertex        | Triangles | 99.8%    | 1.6x (2.8x) | 0.98 (0.92) | 6-10 ms   |
| 2B Checkerboard cage          | Triangles | 100%     | 1.7x (5.1x) | 0.96 (0.87) | 6-12 ms   |

- **Hexagons**: the share of cells with six sides, at about 3,000 cells. Smaller cells bring it
  closer to 100%, because they only add hexagons.
- **Cell sizes**: how many times as big the big cells are as the small ones, by area (95th against
  5th percentile).
- **Roundness**: 1 is a regular hexagon. 0.94 is one that's stretched to 1.5 times its length, and
  0.84 one that's stretched to twice its length.
- **Per frame**: how long one frame takes to compute while you drag a vertex of a painted model,
  with about 13,000 cells.
- **In brackets**: a difficult model. Only about one in ten was worse.

From 700 to 12,000 cells, sizes and roundness of 1A and 2A stayed nearly the same.

1A and 1B were measured on the quad cages, 2A and 2B on the triangle meshes, which are simpler
shapes. So don't compare the classes by this table. [Which one?](#which-one) compares them on the
same rock.

# The editor

You work in one 3D view. It shows the smooth, painted model with the cage over it, and the tools for
modeling and painting are side by side. All four approaches share this editor. But 1B and 2B put
another cage between yours and the cells, and their sections say what's different there.

## What gets computed

```text
cage -> smooth shape -> even map -> cells -> colors -> screen
```

You only change the cage, the cell size and the colors. Everything else follows:

| You                  | Computed again                    | 13,000 cells | 50,000 cells |
| -------------------- | --------------------------------- | ------------ | ------------ |
| Drag cage vertices   | Shape, even map, corners of cells | 5-7 ms       | 7-9 ms       |
| Change the cell size | Cells and their colors            | 5-7 ms       | 19-23 ms     |
| Extrude or loop cut  | Everything                        | 10-17 ms     | 18-30 ms     |
| Paint (one picture)  | Nothing                           | < 0.01 ms    | < 0.01 ms    |
| Open a model         | Everything                        | 10-49 ms     | 14-57 ms     |

These are times for 1A and 2A on eight models, on one fast core of a Core Ultra 9 275HX. On its slow
cores, dragging took a third longer. A frame at 60 Hz has 16.7 ms, so dragging fits. Cages with many
faces take longer. With 1,280 triangles, 2A took 10 ms per frame.

**Every frame starts from scratch**, instead of continuing from the last one. So what you see only
depends on what's saved, and undo gives back exactly what was there.

While you drag, the cells glide along. In tests, a vertex moved by about a fifth of a cell per
frame, and the cells usually moved by less than a tenth. A flyer with very thin wings was the worst
of six models: in one of five frames some cells jumped, but less than 1% of them.

## From the cage to the cells

![A cage, its evenly divided faces, and the same cells after sliding](image/evening_out.png)

Blue cells are small, orange ones are big. Middle: every cage face is divided evenly, and the big
cells are 4.6 times as big as the small ones. Right: after sliding, it's 2.3 times.

1. **Smooth shape.** Split every cage face in four, and move every vertex to a weighted average of
   its surroundings. Do that three or four times. One rule covers quads and triangles, so a cage can
   mix them.
2. **Even map.** Divide the cage faces evenly into about 3,000 small triangles. Then slide their
   corners along the shape. In each of 20 rounds, every corner moves toward the middle of the
   triangles around it, and bigger triangles pull harder. A step that would fold something over or
   cut off a tip gets shorter.
3. **Cells.** Divide the cage faces again, now by the cell size, and group the small triangles into
   cells. How exactly depends on the approach. The map tells where on the shape each corner goes.
4. **Colors.** A picture is a list with one color per cell. Look up every cell there.
5. **Screen** (not tried). Draw the map's triangles, and let the pixel shader work out which cell
   each pixel is in. Then small cells cost no more than big ones, and a brush stroke only changes a
   few numbers on the GPU. Light the whole cell the same way, and it stays one solid color.

Three rules hold it together:

- **The map doesn't know the cell size.** So a new cell size never changes the shape and never moves
  the paint.
- **"Which cell is here?" is plain arithmetic.** For any place on a cage face, it takes 5 to 15
  nanoseconds. Painting, picking, drawing and keeping paint all come down to that question.
- **Rows belong to face loops.** Opposite sides of a quad need equally many rows, and so do all
  three sides of a triangle. So each loop gets one number of rows: its width divided by the cell
  size. The width is the average length of the edges that the loop crosses, measured along the
  smooth shape. Triangles that touch each other count as one loop.

## Modeling

![The same cage with a slim, a fuller and a full shape](image/fullness.png)

The same cage without any fullness, with half of it, and with all of it.

Start with a box, a ball or a cage that you already have. Then select vertices, edges or faces, and
use the tools that you know: move, turn, scale, extrude, inset, loop cut. These help, too:

- **Fullness.** A smooth shape shrinks away from its cage, so you'd have to exaggerate everything.
  This slider adds back what's missing, once. Repeating that until the shape goes through every
  vertex was tried too, and gave lumps.
- **Grab the shape itself.** Click any place on the smooth shape and pull. The program moves the
  cage vertices around it so that this place follows the pointer. In 113 test pulls it did so
  exactly. With a single vertex, you'd have to pull 2.5 to 2.9 times as far.
- **Arm.** Extrudes the selected faces in several steps, along a curve. The end turns to face the
  way you pull. The second arm in the session was made that way.
- **Crater and tunnel.** A crater is an inset whose middle is pushed in. A tunnel takes away the
  faces around two vertices, and joins the two openings with quads.
- **Odd spots as dots.** Show right in the cage where cells can't be ordinary hexagons. Then you can
  put those spots where nobody looks.
- **Mirror** (not tried). Compute one half as a surface that ends at the mirror plane, and show it
  twice. Then both sides match exactly. In 2A, the half cells at the plane join up to whole ones. In
  1A and 2B, the plane stays visible as a straight seam.

## Cell size

![Paint with cells of three sizes, and close up](image/resolution.png)

Top: painted with 1,660 cells (middle), and what that becomes with 558 and with 18,700 cells.
Bottom, close up: the painted cells, then cells half as wide that copy the color under them, then
the same cells after a vote.

- The cell size is a length, for example 0.5 meters. Give a whole level the same one, and all its
  solids match. A bigger solid gets more cells, not bigger ones.
- Every loop has at least one row, so the cage limits how big cells can get: one per quad in 1A, one
  per vertex in 2A, and one per two triangles in 2B. In 1B, the hidden cage is the limit.
- At a new cell size, the cells of the picture that you painted on last **vote** for the new colors.
  The ones around each new cell count, and nearer ones count more. Copying the color underneath
  makes borders look like the teeth of a comb.
- A vote keeps areas and their borders. But it can lose single cells, and tear thin lines. So a cell
  that sits exactly where an old one was just keeps its color.
- **Every size that you painted at keeps its own picture.** When you go back, each cell is as you
  left it, except where you painted since, or where a loop was cut or got new rows. A stroke goes
  into all pictures: in the others, it colors every cell whose middle it covers. With ten pictures,
  that takes 1 to 12 ms per brush step.
- So you can block in big areas with big cells first, and add details with small cells later.
- The same model with bigger cells could also be its version for far away (not tried).

Dragging vertices never adds or removes cells. When a part gets longer, its cells get longer with
it. When you let go, every loop that became more than 15% too wide or too narrow gets a fitting
number of rows again, and its cells vote. That took about 10 ms, and all cells outside of those
loops kept their colors.

## Painting

![Pencil, line, stripe, paint bucket, symmetry and custom brush on a mug](image/painting_tools.png)

Top: pencil in two sizes, lines, stripes. Bottom: paint bucket, symmetry, custom brush. The dots,
arrows and curves show what the pointer did.

The tools only need two things. The first is the cell under the pointer: a ray finds a triangle of
the map, and arithmetic finds the cell in it. The second is the list of cells around a cell, in
order.

| Tool         | What it does on the model                                                |
| ------------ | ------------------------------------------------------------------------ |
| Pencil       | Paints the shortest row of cells between two pointer positions           |
| Brush size   | Adds all cells that are up to one, two or more steps away                |
| Line         | The same as one long pencil step                                         |
| Stripe       | Paints a whole row of cells around the model with one click              |
| Paint bucket | Spreads through shared sides for as long as the color stays the same     |
| Symmetry     | Runs the same tool a second time, at the mirrored place on the model     |
| Custom brush | Stamps a pattern onto the cells around the pointer, as if they were flat |
| Base coat    | Paints a whole cage face or face loop with one click                     |
| By rule      | Paints all cells that face some direction, or that are inside a box      |

- A cell stores one number, its color's place in a palette. So changing a palette color recolors the
  whole model.
- A stripe is a row of cells in a face loop of quads. Elsewhere, cut the model with a plane, and
  paint every cell that the plane crosses.
- Symmetry mirrors the pointer, not the cells. The cells on the two sides aren't always exact mirror
  images, and copying paint from cell to cell would tear thin lines apart.
- Offer a view without light. Otherwise the same palette color looks different on every side of the
  model.

## What happens to the paint

A cell's address is a place on the cage, such as "face 12, 0.3 across, 0.7 up". It's never a
position in space. So every modeling tool only has to say where each new face lies on the old ones.

| Edit                   | What happens to the paint                                              |
| ---------------------- | ---------------------------------------------------------------------- |
| Move vertices          | Nothing, until a loop gets new rows when you let go                    |
| Loop cut               | Nothing at this cell size, because the cut snaps between two rows      |
| Extrude, inset, crater | Every old cell keeps its color. The new side faces start blank         |
| Tunnel                 | The same. If it joins two loops, one gets new rows, and its cells vote |
| New cell size or rows  | The old cells vote for the new colors                                  |
| Flip an arrow (1A)     | The cells of that loop shift by less than one cell, and vote           |
| Switch the approach    | The old cells vote for the new colors                                  |

Deleting, joining and turning edges would follow the same rule (not tried).

**Loop cuts have two limits.** A cut can't snap in all pictures at once. In the pictures of other
cell sizes, the cells of that loop shift a bit, and vote. In 96 test cuts, 1% of those cells got
another color in a picture with cells twice as wide, and nearly none in one with cells half as wide.
And a loop with only one row has no line to snap to. The cut gives it a second one, and its cells
vote.

In tests with a random color on every cell, 1,143 loop cuts on 85 cages didn't recolor any of 2.4
million cells, or shift one on the cage. (One cage was left out, because most of its faces have no
area.) 144 extrusions on nine models kept the color of every old cell. Every trip to other cell
sizes and back ended with exactly the same picture.

Switching was tried between all four approaches, on seven models with 60 spots of paint each. A
switch changed the color of 5% to 9% of the surface, nearly always at borders between colors.

## Borders and sharp edges

![An open valley, and a mesa with a sharp rim](image/borders.png)

Top: an open surface. Bottom: a mesa whose rim is marked as sharp (orange).

- **Open surfaces** end in a smooth line, and the cells fill everything up to it. In 1A and 2B, the
  cells at the border are hexagons too, only a bit bigger or smaller. In 2A, they're half cells.
- **Sharp edges** are averaged only along themselves, and points on them don't slide. Cells simply
  fold over the edge.

Borders were tried with 1A, 2A and 2B on open valleys, and with 1A and 2A on an open tube. Sharp
edges were tried with 1A and 2A on the mesa. 1B was only tried on closed shapes without sharp edges.

## What gets saved

| Saved     | What it is                                                   |
| --------- | ------------------------------------------------------------ |
| Cage      | Vertices, faces, sharp edges, and the fullness               |
| Cell size | With the width that every loop had when it got its rows      |
| Approach  | With its arrows (1A), hidden cage (1B) or cuts (2B)          |
| Pictures  | One number per cell, for every cell size that you painted at |
| Palette   | The colors                                                   |

That's so little that undo can simply keep the old versions. A picture with 10,000 cells takes 10
KB.

A game (not tried) can load the same file and compute the rest, just like the editor does when it
opens a model. Or the editor exports a plain mesh, with one color per cell.

# Can a topology be entirely hexagons?

Yes. One rule decides what's possible. For any closed topology, add up:

- `6 - sides` for every cell
- `6 - 2 * cells` for every corner, where `cells` is how many cells meet there

The total is always `12 * (1 - holes)`, no matter how many cells there are. An ordinary corner joins
three cells and adds 0, so:

- If every corner is ordinary, a solid without holes needs twelve pentagons, like a soccer ball (or
  six cells with four sides).
- A corner that joins only two cells adds 2. Six of those cover the 12, and then every cell can be a
  hexagon.
- A donut's total is 0, so it can be perfect. Every further hole takes six corners that join four
  cells (-2 each).
- An open surface has no such total. It can be ordinary hexagons all the way to its border.

![A ball made of 6, 24, 96 and 384 hexagons](image/ball_of_hexagons.png)

Every ball here is made of hexagons only: 6, 24, 96 and 384. All of them have the same six odd
corners. Cells that touch one are orange.

![A 4-sided cell, a 2-way corner, an 8-sided cell, a 4-way corner](image/odd_spots.png)

Odd spots up close: one 4-sided cell, a 2-way corner, one 8-sided cell, a 4-way corner. A 2-way
corner looks like a pair of pentagons. A 4-way corner looks like a small cross. Only there, and at
even rarer 5-way corners, can two hexagons touch at just a point.

So "entirely hexagons" is true by count, but any solid that isn't a donut still has a few spots that
look slightly different. No method can remove them. What an approach decides is how many extra ones
there are, and where they go.

# From triangles to hexagons

![Two recipes, from triangles to hexagons](image/two_recipes.png)

Every approach divides a cage into small triangles, and then uses one of two recipes to turn them
into cells:

- **One cell per vertex** (top). Draw a cell around every vertex. It gets as many sides as the
  vertex has edges. The orange vertex has five edges, so its cell has five sides.
- **One hexagon per dark triangle** (bottom). Color the triangles dark and light like a
  checkerboard, so that neighbors always differ. Every dark triangle takes a third of each of its
  three light neighbors, and that always makes a hexagon. It needs an even number of edges at every
  vertex. Half as many cells as edges meet there. The vertex in the middle has four edges, so it
  becomes a 2-way corner (between the orange cells). At an open border, a light triangle has only
  two dark neighbors, so they share all of it. A dark one gets its sixth corner in the middle of its
  border side.

Both have the same useful property. Splitting triangles into smaller ones only adds vertices with
six edges, so everything odd stays on the vertices of the coarse cage. **If the coarse cage is
right, every cell size is.** Small cells that had to find their own places got to only 81% to 85%
hexagons.

So an approach comes down to two choices:

| Where the coarse cage comes from | One cell per vertex | One hexagon per dark triangle |
| -------------------------------- | ------------------- | ----------------------------- |
| The cage that you model          | 2A                  | 1A, 2B                        |
| A hidden cage from the program   | 1B                  | 1B with the repair from 2B    |

# Class 1: Quad cage

## 1A. One hexagon per small quad (recommended)

![A craft: cage, odd corners, painted, from behind, changed, smaller cells](image/craft.png)

A craft made of 156 quads, with 2,894 hexagons. Top: its cage, its 23 odd corners, and painted. Two
cells meet at the orange corners, four or five at the blue ones. Bottom: from behind, then with a
longer nose and the pods moved back (orange vertices), then with cells half as wide. The nose got
another loop cut after the painting, and not one cell changed.

You model the way you do now, with quads and face loops. The cells come from this:

1. If the cage has faces that aren't quads, cut every face once, from its middle to the middles of
   its sides. A triangle becomes three quads, and a quad four.
2. Give every face loop an arrow that points across it.
3. In every quad, both arrows now point away from one corner and toward the opposite one. Those are
   its low corner and its high corner.
4. Divide the quad into small quads, by the rows of its two loops. Cut every small quad from low to
   high. Looking up along the cut, the right half is dark and the left half is light.
5. Every dark half takes a third of each of its three light neighbors. That makes one hexagon per
   small quad.

![Arrows, heights and cuts, dark and light halves, hexagons](image/arrows.png)

The steps around a 3-way pole: one arrow color per face loop, then how high the corners are (3 is
higher than 2) and the cuts, then the halves with three rows per face loop, then the hexagons. The
pole has become a 2-way corner (between the orange cells), and slid a bit to the left.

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

**Choosing the arrows.** Start with random arrows, and keep every flip that removes odd corners. Do
that 24 times, and take the best result. After an edit, only new loops choose. The old ones keep
their arrows, and with them their cells and paint. You can also flip an arrow by hand, to move odd
corners to a better place. That usually adds a few.

**Inside a cage quad, the cells are a 2D hexel grid.** Cell `(i, j)` counts from the low corner. Its
neighbors are `(i + 1, j)`, `(i, j + 1)`, `(i + 1, j + 1)`, and the same three with a minus.

**Loop cuts leave the cells alone.** The cut snaps to the line between two rows. Both halves keep
the arrow, and share the rows. Only the smooth shape gets a bit tighter there, as always, and the
cells move along with it.

Good and bad:

- Good: hexagons only, and a loop cut keeps all cells and their colors.
- Good: stripes follow the face loops, so you can plan them while you model.
- Good: every face loop has its own number of rows, so long parts don't get long cells.
- Bad: cells are only as even as the cage lets them be. On one in ten test cages, the big ones were
  more than 7 times as big as the small ones. Evenly spaced face loops help, and so does 1B.
- Bad: face loops run around the whole model. A tunnel can join two of them, and then one has to
  take over the other's arrow and rows.
- Bad: a loop that crosses itself can force extra odd corners. A cage in `Squid1.blend` has 32 such
  crossings, and it needed 26 odd corners.
- Bad: very thin tips. On 5 of the 86 cages, the cells missed a spot of the shape by more than half
  a cell, and on 10 with cells half as wide. A map four times as fine brought those 10 down to none,
  but takes longer. On 2 cages, more than 1% of the cells had a fold.

## 1B. Hidden cage

![An island: cage, hidden cage, cells, cell sizes, after an edit](image/hidden_cage.png)

An island with a mast. Top: the cage with cells from 1A, the hidden cage, and the cells from that.
Bottom: cell sizes with 1A, then with 1B (blue cells are small, orange ones are big), then the
hidden cage after the bow was pulled out. Only the orange triangles are new.

Your cage only makes the shape. The cells come from a second cage, which the program lays over the
smooth shape, and which you never see. All its triangles are about the same size, so the cells are
too. On the island, the big cells are 2.0 times as big as the small ones, and 2.9 times with 1A.

1. Start with the small triangles of the smooth shape.
2. Repeat eight times: split long edges, merge short ones, turn edges where that brings vertices
   closer to six edges, and slide the vertices along the shape. About 100 vertices are left. Then do
   the repair from step 5 until nothing changes anymore.
3. Make the even map from this cage instead of yours: put a new vertex in the middle of every edge,
   and slide all of them along the shape. Do that twice.
4. Divide the hidden cage into cells as in 2A. With the repair from 2B, it can also give hexagons
   only. That worked on 85 of the 86 quad cages, typically with 18 odd corners, but it wasn't tried
   live.
5. After an edit, don't start over. Split, merge, turn and slide only where edges became too long or
   too short. While you drag, every frame repairs the cage from before the drag. The repair needs a
   limit, because it would add triangles forever where a shape folds over itself.

**Step 5 keeps most cells where they are.** In 190 random edits on 19 models, moving a vertex
usually kept all hidden triangles, and an extrusion typically kept more than 80% of them. Laying a
new hidden cage after every edit is no alternative: on five of seven models, most of its vertices
ended up somewhere else, even far from the edit.

**Paint** needs a search here instead of arithmetic. Cells in hidden triangles that didn't change
keep their color. Every other cell looks for the old cells at its place on your cage. If one is
closer than 0.4 cells, it takes its color. Otherwise, they vote. While you drag, that adds 1 to 4 ms
to the frames in which hidden triangles changed. In 190 random edits on painted models, each edit
changed the color of 1.4% of the surface on average, nearly always at borders between colors. Small
details suffer more: of 60 single painted cells, about 40 were left after ten edits.

**Save the hidden cage**, and don't compute it again when you open the model. Tiny rounding
differences can lead to another one. Two builds of the test engine laid 105 and 106 vertices on the
same island.

Good and bad:

- Good: the most even cells, no matter how the cage is built. You don't have to think about poles
  and loops. So it's the way out for cages that 1A or 2A can't handle well.
- Good: works for both classes. On the 12 triangle meshes, the big cells were only 1.4 times as big
  as the small ones, and 99.3% were hexagons.
- Bad: small details near an edit can get lost.
- Bad: rows of cells don't follow the face loops, and a typical quad cage gets 34 odd cells.
- Bad: thin parts. On 6 of the 86 quad cages and 1 of the 12 triangle meshes, something folded over
  or was missed. In edits, arms that were thinner than the hidden triangles got cut off. And thin
  shapes need more hidden triangles: a flyer with thin wings took 20 ms per frame, while most models
  took 7 to 10. (Pulling a part out very far adds about 2 ms.)

# Class 2: Triangle cage

Both approaches divide the same kind of cage into small triangles. They differ in where the cells
go:

- **2A** draws a cell around every small vertex. So a cage vertex with five edges becomes a cell
  with five sides, and not all cells are hexagons.
- **2B** draws a hexagon around every second small triangle. So all cells are hexagons, and what's
  odd are the corners where two or four of them meet. That only works if the cage can be colored
  like a checkerboard, and the program makes sure of that.

## 2A. One cell per vertex (recommended for triangles)

![An arm from one triangle, and an arm from a vertex](image/arms.png)

Left: an arm that grew from one triangle, and its odd cells up close, with eight sides (blue) and
with four (orange). The orange one at the right edge belongs to the ball, and has five. Right: an
arm that grew from a vertex with all six triangles around it. Its odd cells have seven sides (blue)
and five (orange), and hardly stand out.

1. Take the cage as it is. It can also mix triangles and quads.
2. Divide every triangle into `n * n` small ones. Divide every quad by the rows of its two loops,
   and cut every small quad in two, from the quad's first corner toward its third. Extruding orders
   the corners so that all cuts in a ring lean the same way.
3. Draw a cell around every small vertex.

That's all of it. There are no arrows and no checkerboard.

**Where the odd cells go.** A cell can only be odd on a vertex of the cage, and it has as many sides
as that vertex has edges. The diagonal of a quad counts as an edge, too. If the editor shows those
diagonals as thin lines, you can see every odd cell in the cage.

**Grow things from vertices.** Arms, craters and tunnels should start from a vertex with all the
triangles around it, as in the picture. Their side faces stay quads. So every ring of an arm gets
its own number of rows, and one more ring adds no odd cell.

Good and bad:

- Good: the simplest approach, and the cells are round.
- Good: three cells meet at every corner. So cells never touch at just a point, and thin lines
  always look connected.
- Good: nothing runs around the model. An edit only changes the cage where you make it.
- Bad: not entirely hexagons. Vertices with three or four edges even turn into cells with three or
  four sides, which stand out. Aim for five to seven.
- Bad: triangles that touch each other all get the same number of rows. So small triangles get small
  cells, and the sliding only evens out a part of that. And when they get much bigger on average,
  all of them get new rows at once, and all their cells vote.
- Bad: at the border of an open surface, the cells are cut in half.

It also takes cages of quads only, but 1A makes rounder cells from those (0.90 instead of 0.83).

## 2B. Checkerboard cage

![A cage with four arms, its checkerboard, painted](image/checkerboard_cage.png)

Left: a cage with four arms. The orange vertices have an odd number of edges. Middle: six cuts (red,
not all of them visible) make it a checkerboard. Right: the painted model, with 3,168 cells. All of
them are hexagons.

In a checkerboard, every triangle is either dark or light, and neighbors always differ. That's all
it takes for a topology of hexagons only:

1. Model any closed triangle cage with ordinary tools.
2. The program makes it a checkerboard, by cutting a few edges in two.
3. Divide every triangle into `n * n` small ones. Inside a dark triangle, the small ones that point
   the same way are dark. Inside a light one, they're light.
4. Every small dark triangle becomes a hexagon.

![Insetting a patch, and cutting an edge between two odd vertices](image/keep_checkerboard.png)

Left: an inset. The new triangle next to an old one gets the opposite color, and that decides how
the side quad is cut. Right: a repair. The orange vertices have five edges each. Cutting the edge
between them gives both a sixth one, and the checkerboard is back.

Your own cage never changes, and the smooth shape still comes from that. The cuts are a list that's
saved next to it. The even map comes from the checkerboard, by putting new vertices in the middle of
its edges, as in 1B. This is how the cuts stay up to date:

```text
after every edit:
  repeat the saved cuts, except for those whose edge is gone
  while there are vertices with an odd number of edges:
    walk from one of them to another. Every step crosses the far edge of a triangle,
      and ends on the vertex behind it
    cut every edge that the walk crossed in two
  save the new list of cuts
```

Every cut gives the vertices on both sides of the edge one more edge. So both ends of the walk
become even, and everything in between stays even. If the model has a hole, that isn't always
enough. When the colors still don't fit, try other walks. On an open surface, the vertices at the
border don't matter, so a walk can end there, too. (Only an open valley that needed no cuts was
tried.)

What the tests showed:

- The repair worked after all of 800 random edits on two cages. It usually took one or two cuts and
  a few milliseconds. A typical edit left 99% of the checkerboard as it was, and with it the cells
  and their paint. The worst one left 79%. New cells can look for their color as in 1B, but that
  wasn't tried together with the repair.
- *Extrude* and *Inset* don't need any cuts if their side faces stay quads. The program then cuts
  each quad the way that the triangle next to it asks for.
- All 12 triangle meshes became checkerboards. A typical one got 6 odd corners, and a difficult one
  36.

Good and bad:

- Good: hexagons only, from any closed triangle cage, and edits stay local. Dragging took 6 to 12 ms
  per frame.
- Bad: the most parts of all approaches. Odd corners appear wherever the program had to cut, so you
  can't see them in your own cage.
- Bad: small triangles get small cells, as in 2A.
- Bad: turning or splitting single edges adds about three odd corners each time. Extruding whole
  patches keeps the cage cleaner.
- Bad: two tiny cages, with 4 and 16 triangles, came out with folds, and their cells jump while you
  drag.

# Which one?

![The same rock from triangles and from quads](image/same_rock.png)

The same rock, modeled and painted twice. Top: triangles with 2A. Bottom: quads with 1A. Middle: the
odd spots. Blue ones have too many sides or cells, orange ones too few.

| On this rock | Quads (1A) | Triangles (2A) |
| ------------ | ---------- | -------------- |
| Cage faces   | 114        | 110            |
| Hexagons     | 100%       | 99.2%          |
| Odd spots    | 24 corners | 32 cells       |
| Cell sizes   | 2.7x       | 2.5x           |
| Roundness    | 0.91       | 0.94           |

Once it's painted, you can hardly tell them apart. So decide by how you like to model:

|                    | Quads (1A)                                | Triangles (2A)               |
| ------------------ | ----------------------------------------- | ---------------------------- |
| A new row of faces | Loop cut, around the whole model          | Stays where you add it       |
| Stripes            | Follow the face loops                     | Cut the model with a plane   |
| Cell size          | Every face loop has its own rows          | Follows the cage's triangles |
| Good for           | Planned shapes such as veehiicuuls, rocks | Rocks that grow step by step |

This is what each step adds to a cage that has no odd spots yet:

| Step                         | 1A         | 2A                             | 2B        |
| ---------------------------- | ---------- | ------------------------------ | --------- |
| Arm or crater, from one face | 6 corners  | 3 cells with 4 sides, 3 with 8 | 6 corners |
| Arm or crater, from a vertex | 6 corners  | 6 cells with 5 sides, 6 with 7 | 6 corners |
| One more ring in an arm      | 0          | 0                              | 0         |
| Loop cut                     | 0          | -                              | -         |
| Tunnel between two vertices  | 14 corners | 12 cells with 7 sides          | 6 corners |

**What about 1B?** It has the most even cells, and any closed cage will do. But small details near
an edit can get lost, thin parts are a problem, and rows of cells don't follow your cage. So it's
for models that don't work well with the other two.

**2A or 2B?** Take 2A. Its cells are rounder, its odd cells blend in, and it has fewer parts. 2B is
for when you really want hexagons only from triangles. That could be a switch in the editor.

**It's the same idea underneath.** 1A and 2B both give every edge of the cage an arrow, so that dark
is on its left. In a quad, opposite arrows have to point the same way. In a triangle, the three
arrows have to run in a circle. If every face manages that, the cage gives hexagons only, even if it
mixes quads and triangles. If not, there are two ways out: cut every face into quads, as 1A does, or
cut a few edges, as 2B does. 21 of the 86 quad cages also have other faces, mostly triangles. 9 of
those worked as they were, and the other 12 once they were cut into quads.

And you can switch later. The cage and the shape stay the same, and the old cells vote for the new
colors. For that, 2B first cuts every quad in two.

# Tried and dropped

- **Continuing from the last frame** instead of starting from scratch. After a drag, the farthest
  cell was usually 2.5 to 3.6 cells away from where it belonged.
- **Letting every cell vote after an edit**, even those that didn't move. Single painted cells got
  lost.
- **Small cells that find their own places**, without a coarse cage first: 81% to 85% hexagons.
- **Automatic quads as the hidden cage**, from Blender's QuadriFlow remesher. It worked on 83 of 86
  cages, but the cells weren't more even than with triangles.
- **A smooth shape that goes through every cage vertex**: it gets lumps.
- **Zigzag rows in 1A**: letting the arrows of small rows alternate, like bricks in a wall, should
  give rounder hexagons where face loops cross at right angles. It added 16 to 48 odd corners, and
  the cells barely got rounder.
- **Joining triangles into quads first**, then using 1A. It gave hexagons only, but dense meshes got
  56 to 283 odd corners, and on tiny ones some hexagons touched themselves. 2B does better on both.
- **Stripes through opposite sides in 1A**: they close too, but they leave the face loop, and some
  wind through the whole model first.
- **Copying paint to mirrored cells** instead of mirroring the pointer: 161 breaks in the lines of
  120 strokes.

# Suggested order

1. **The engine and one view, with 1A**: cage, smooth shape, even map, cells, and a pencil. That's
   already a complete workflow for quad cages, with one cell size.
2. **Cell sizes and paint**: a picture per size, voting, and the rest of the painting tools.
3. **2A**: the shape, the map and the paint already work for triangles then. What's new is one cell
   per vertex, and tools that grow things from vertices.
4. **Helpers**: grabbing the shape, fullness, odd spots as dots.
5. **1B**, once you have a model whose cells are too uneven. **2B**, if 2A's odd cells bother you.

`k-games-1\Program\mesh-modeler` could be the starting point. It already has selecting, extruding,
insetting, loop cuts, a smooth view for quads, and a tool that paints faces.

# References

- [Quad/Triangle
  Subdivision](https://www.research.autodesk.com/publications/quad-triangle-subdivision/): one
  smoothing rule for cages that mix quads and triangles. Split every face, then average.
- [Phong Tessellation](https://history.siggraph.org/?p=195171): bulges flat triangles with the
  directions at their corners. That's how a cell's corners land on the smooth shape instead of on
  the map's flat triangles.
- [Direct Manipulation of Free-Form
  Deformations](https://cs.brown.edu/~jhughes/papers/Hsu-DMO-1992/main.htm): pull the shape itself
  instead of its control points.
- [A Remeshing Approach to Multiresolution
  Modeling](https://cg.cs.tu-dortmund.de/publications/2004-remeshing.pdf): has the four steps of 1B:
  split, merge, turn, slide.
- [Reconfiguration of colorings in triangulations of the sphere](https://arxiv.org/abs/2210.17105).
  Section 2 has the rule behind 2B: without holes, if every vertex has an even number of edges,
  three colors are enough for the vertices. Dark triangles have those colors in one order, and light
  ones in the other.
- [Hexagonal Global Parameterization of Arbitrary
  Surfaces](https://web.engr.oregonstate.edu/~zhange/images/HexParam.pdf): covers a surface with an
  almost regular hexagon pattern.
