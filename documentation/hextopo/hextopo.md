# Hextopo

This document describes ways to model smooth surfaces and closed solids whose topology is made of
hexagon cells, so that terrain can be painted like a 2D hexel grid. There are two classes, by what
you model with:

1. A quad subdivision surface
2. A triangle subdivision surface

Nothing here depends on one particular subdivision method. The cells only need a smooth surface that
was made from a cage.

Every approach was tried with throwaway scripts, which aren't in the repo. The models in the
pictures were made up for this document. The numbers also cover 86 closed, single-piece subdivision
cages from `Worlds\Blender\Models`, and 12 closed triangle meshes from `Worlds`, `ZoomTracks` and
`k-games-1`. Ideas that weren't tried say so.

# Short version

![A flyer, an island, a rock and a star, painted cell by cell](image/overview.png)

One painted model per approach: 1A, 1B, 2A and 2B.

- **A cell is a pixel.** Pencil, line, paint bucket, symmetry and custom brushes work straight on
  the model, and in the same way for every approach.
- **Aseprite itself works too.** A topology of hexagons only unfolds into a picture with exactly one
  pixel per cell. Paint that, save it, and reload it.
- **Model and paint in any order.** Paint belongs to the faces of the cage, so it stays when you
  move, extrude or cut. Only 1B has to copy it.
- **Both bases can give hexagons only.** The price is a few *odd corners*, where two or four cells
  meet instead of three. Typical models have 6 to 30 of them, among thousands of cells.
- **Recommendation: 1A first.** It takes the quad cages that you already make, and it worked on all
  86 test cages. With Blender and Aseprite, it's a complete workflow that only needs one script and
  a set of nodes. 2B comes second. It gives triangle cages the same hexagons, canvas and tools.

| Approach                      | You model | Hexagons      | Sizes       | Canvas | Paint  |
| ----------------------------- | --------- | ------------- | ----------- | ------ | ------ |
| 1A One hexagon per small quad | Quads     | 100%          | 2.2x (7.0x) | Pixels | Stays  |
| 1B Hidden cage                | Quads     | 98.5% or 100% | 1.3x-2.1x   | Either | Copied |
| 2A One cell per vertex        | Triangles | 99.5%         | 1.5x (2.6x) | Hexels | Stays  |
| 2B Checkerboard cage          | Triangles | 100%          | 1.6x (2.3x) | Pixels | Stays  |

- **Hexagons**: the share of cells with six sides, at about 1,000 to 2,000 cells. More cells bring
  it closer to 100%, because splitting only adds hexagons.
- **Sizes**: how many times bigger the big cells are than the small ones (95th against 5th
  percentile of area) on a typical test model. In brackets: the same for a difficult one, which only
  one in ten models exceeded.
- **Canvas**: what the flat picture of a model is made of. Aseprite can paint pixels. Hexels need a
  2D hexel editor. 1B can give either one.
- **Paint**: what happens to it when you add or remove cage faces. Moving vertices never changes it.
  *Stays*: cells keep their address and their color. *Copied*: cells are rebuilt, and each one takes
  the color of the nearest old one.

# The editor

You work in one 3D view. It shows the smooth, painted model with the cage over it, and the tools for
modeling and painting are side by side. This chapter holds for every approach. Only 1B keeps its
paint in another way.

## What gets computed

```text
cage -> smooth shape -> even map -> cells -> colors -> screen
```

You only change the cage, the cell size and the colors. Everything else follows:

| You                  | Computed again                    | 13,000 cells | 50,000 cells |
| -------------------- | --------------------------------- | ------------ | ------------ |
| Drag cage vertices   | Shape, even map, corners of cells | 6-10 ms      | 8-16 ms      |
| Change the cell size | Cells and their colors            | 6-11 ms      | 23-37 ms     |
| Extrude or loop cut  | Everything                        | 11-24 ms     | 22-35 ms     |
| Paint with a brush   | Nothing                           | < 0.01 ms    | < 0.01 ms    |
| Open a model         | Everything                        | 10-60 ms     | 18-73 ms     |

A frame at 60 Hz has 16.7 ms, so dragging fits, even though only one CPU core works on it.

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
   cells. Only this step depends on the approach. The map tells where on the shape each corner goes.
4. **Colors.** Look up every cell in the picture that you paint.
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
  size.

## Cell size

![Paint with cells of three sizes, and close up](image/resolution.png)

Top: painted with 1,660 cells (middle), and what that becomes with 558 and with 18,700 cells.
Bottom, close up: the painted cells, then cells half as big that copy the color under them, then the
same cells after a vote.

- The cell size is a length, for example 0.5 meters. Give a whole level the same one, and all its
  solids match. A bigger solid gets more cells, not bigger ones.
- At a new cell size, the painted cells around each new cell **vote** for its color, and nearer ones
  count more. Copying the color underneath makes borders look like the teeth of a comb. Only a cell
  that sits exactly where an old one was keeps its color without a vote.
- **Every size that you painted at keeps its own picture.** Go back, and each cell is as you left
  it. New strokes go into all pictures, so they never contradict each other. With ten pictures, that
  takes 1 to 12 ms per brush step.
- So you can block in big areas with big cells first, and add details with small cells later.
- The same model with bigger cells could also be its version for far away (not tried).

Dragging vertices never adds or removes cells. When a part gets longer, its cells get longer with
it. When you let go, every loop that became more than 15% too wide or too narrow gets a fitting
number of rows again. That took about 10 ms, and all cells outside of those loops kept their colors.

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
position in space.

| Edit                   | What happens to the paint                                              |
| ---------------------- | ---------------------------------------------------------------------- |
| Move vertices          | Nothing                                                                |
| Loop cut               | Nothing. The cut snaps between two rows, so no cell changes            |
| Extrude, inset, crater | Every old cell keeps its color. The new side faces start blank         |
| Tunnel                 | The same. If it joins two loops, one gets new rows, and its cells vote |
| New cell size or rows  | The new cells vote                                                     |
| Flip an arrow (1A)     | The cells of that loop shift by less than one cell, and vote           |
| Switch the approach    | The new cells vote                                                     |

In tests with a random color on every cell, 1,143 loop cuts on 85 cages didn't move or recolor any
of 2.4 million cells. (One cage was left out, because most of its faces have no area.) 144
extrusions on nine models kept the color of every old cell. Every trip to other cell sizes and back
ended with exactly the same picture. Switching was only tried from 1A to 2A. There, no cell inside a
painted area changed its color, only some at the borders between colors.

## Helpers while modeling

![The same cage with a slim, a fuller and a full shape](image/fullness.png)

The same cage without any fullness, with half of it, and with all of it.

- **Fullness.** A smooth shape shrinks away from its cage, so you'd have to exaggerate everything.
  This slider adds back what's missing, once. Repeating that until the shape goes through every
  vertex was tried too, and gave lumps.
- **Grab the shape itself.** Click any place on the smooth shape and pull. The program moves the
  cage vertices around it so that this place follows the pointer. In 113 test pulls it did so
  exactly. With a single vertex, you'd have to pull 2.5 to 2.9 times as far.
- **Arms that turn along.** When you extrude along a curve, the end turns to face the way you pull.
  The second arm in the session was made that way.
- **Odd spots as dots.** Show right in the cage where cells can't be ordinary hexagons. Then you can
  put those spots where nobody looks.
- **Mirror** (not tried). Compute one half as a surface that ends at the mirror plane, and show it
  twice. Then both sides match exactly. In 2A, the half cells at the plane join up to whole ones. In
  1A and 2B, the plane stays visible as a straight seam.

## Borders and sharp edges

![An open valley, and a mesa with a sharp rim](image/borders.png)

Top: an open surface. Bottom: a mesa whose rim is marked as sharp (orange).

- **Open surfaces** have a straight border. In 1A and 2B, the cells there are hexagons too, only a
  bit smaller. In 2A, they're half cells.
- **Sharp edges** are averaged only along themselves, and points on them don't slide. Cells simply
  fold over the edge. 1B was only tried on closed shapes without sharp edges.

## What gets saved

| Saved    | What it is                                                               |
| -------- | ------------------------------------------------------------------------ |
| Cage     | Vertices, faces, sharp edges                                             |
| Division | The cell size, the width of every loop, and the arrows (1A) or cuts (2B) |
| Pictures | One number per cell, for every cell size that you painted at             |
| Palette  | The colors                                                               |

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

- If every corner is ordinary, a solid without holes needs twelve pentagons, like a soccer ball.
- A corner that joins only two cells adds 2. Six of those cover the 12, and then every cell can be a
  hexagon.
- A donut's total is 0, so it can be perfect. Every further hole takes six corners that join four
  cells (-2 each).

![A ball made of 6, 24, 96 and 384 hexagons](image/ball_of_hexagons.png)

Every ball here is made of hexagons only: 6, 24, 96 and 384. All of them have the same six odd
corners. Cells that touch one are orange.

![A 4-sided cell, a 2-way corner, an 8-sided cell, a 4-way corner](image/odd_spots.png)

Odd spots up close: one 4-sided cell, a 2-way corner, one 8-sided cell, a 4-way corner. A 2-way
corner looks like a pair of pentagons. A 4-way corner looks like a small cross, and it's the only
place where two hexagons can touch at just a point.

So "entirely hexagons" is true by count, but anything that isn't a donut still has a few spots that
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
  becomes a 2-way corner (between the orange cells).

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
cells meet at the orange corners, four at the blue ones. Bottom: from behind, then with a longer
nose and the pods moved back (orange vertices), then with cells half as big. The nose got another
loop cut after the painting, and not one cell changed.

You model the way you do now, with quads and face loops. The cells come from this:

1. If the cage has faces that aren't quads, split every face once. Now everything is a quad.
2. Give every face loop an arrow that points across it.
3. In every quad, both arrows now point away from one corner and toward the opposite one. Those are
   its low corner and its high corner.
4. Divide the quad into small quads, by the rows of its two loops. Cut every small quad from low to
   high. Looking up along the cut, the right half is dark and the left half is light.
5. Every dark half takes a third of each of its three light neighbors. That makes one hexagon per
   small quad.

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

**Choosing the arrows.** Start with random arrows, and keep every flip that removes odd corners. Do
that 24 times, and take the best result. After an edit, only new loops choose. The old ones keep
their arrows, and with them their cells and paint. You can also flip an arrow by hand, to move odd
corners to a better place. That usually adds a few.

**Inside a cage quad, the cells are a 2D hexel grid.** Cell `(i, j)` counts from the low corner. Its
neighbors are `(i + 1, j)`, `(i, j + 1)`, `(i + 1, j + 1)`, and the same three with a minus.

**Loop cuts cost nothing.** The cut snaps to the line between two rows. Both halves keep the arrow,
and share the rows.

Good and bad:

- Good: hexagons only, and no cell changes in a loop cut.
- Good: stripes follow the face loops, so you can plan them while you model.
- Good: every face loop has its own number of rows, so long parts don't get long cells.
- Bad: cells are only as even as the cage lets them be. On one in ten test cages, the big ones were
  more than 7 times as big as the small ones. Evenly spaced face loops help, and so does 1B.
- Bad: face loops run around the whole model. A tunnel can join two of them, and then one has to
  take over the other's arrow and rows.
- Bad: a loop that crosses itself can force extra odd corners. A cage in `Squid1.blend` has 32 such
  crossings, and it needed 26 odd corners.
- Bad: very thin tips. On 5 of the 86 cages, the cells missed a spot of the shape by more than half
  a cell. On 2, more than 1% of the cells had a fold.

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
   closer to six edges, and slide the vertices along the shape. About 100 vertices are left.
3. Divide that hidden cage into cells as in 2A. With the repair from 2B, it can also give hexagons
   only.
4. After an edit, don't start over. Split, merge, turn and slide only where edges became too long or
   too short.

Step 4 keeps the cells where they are. In random edits on five models, 69% to 100% of the hidden
triangles stayed each time, and the repair took less than 6 ms. Laying a new hidden cage would move
nearly all cells.

A cell's address is a place on a hidden triangle here. So paint stays wherever the triangle does.
The cells of new triangles would look up their color through your cage, which needs a search instead
of arithmetic. That wasn't tried.

Good and bad:

- Good: the most even cells, no matter how the cage is built. So it's the way out for cages that 1A
  or 2A can't handle well.
- Good: works for both classes.
- Bad: not live at 60 Hz yet. A new hidden cage with 3,000 cells took 27 ms on a typical model, and
  40 ms on a difficult one.
- Bad: rows of cells don't follow the face loops, and a typical model has 34 odd cells.
- Bad: thin parts. On 6 of the 86 quad cages, something folded over or was missed. In edits, arms
  that were thinner than the hidden triangles got cut off.

# Class 2: Triangle base

Both approaches split the same kind of cage into small triangles. They differ in where the cells go:

- **2A** draws a cell around every small vertex. So a cage vertex with five edges becomes a cell
  with five sides, and not all cells are hexagons.
- **2B** draws a hexagon around every second small triangle. So all cells are hexagons, and what's
  odd are the corners where two or four of them meet. That only works if the cage can be colored
  like a checkerboard, and the program makes sure of that.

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

## 2B. Checkerboard cage (recommended for triangles)

![A cage with four arms, its checkerboard, painted](image/checkerboard_cage.png)

Left: a cage with four arms. The orange vertices have an odd number of edges. Middle: six cuts (red,
not all of them visible) make it a checkerboard. Right: the painted model, with 3,168 cells. All of
them are hexagons.

In a checkerboard, every triangle is either dark or light, and neighbors always differ. That's all
it takes for a topology of hexagons only:

1. Model any closed triangle cage with ordinary tools.
2. The program makes it a checkerboard, by cutting a few edges in two.
3. Split every triangle into `n * n` small ones on the smooth surface. Inside a dark triangle, the
   small ones that point the same way are dark. Inside a light one, they're light.
4. Every small dark triangle becomes a hexagon. Relax.

### Making the checkerboard

![Insetting a patch, and cutting an edge between two odd vertices](image/keep_checkerboard.png)

Left: an inset. The new triangle next to an old one gets the opposite color, and that decides how
the side quad is cut. Right: a repair. The orange vertices have five edges each. Cutting the edge
between them gives both a sixth one, and the checkerboard is back.

Your own cage never changes. The cuts are a list that's saved next to it:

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
enough. When the colors still don't fit, try other walks.

*Extrude* and *Inset* don't need any cuts if their side faces stay quads. The program then cuts each
quad the way that the triangle next to it asks for.

### Paint

A dark triangle has `n * (n + 1) / 2` hexagons, a light one has `n * (n - 1) / 2`, and none is
shared. Together they fit into one `n * n` square, which is exactly the picture of a cage quad in
1A. And every dark triangle can always get a light partner of its own, because each triangle has
three neighbors of the other color. So 2B can use 1A's canvas, tools and files as they are.

Cells keep their paint wherever the checkerboard stays the same. Where an edit changes it, the new
cells copy the nearest old ones.

### What the tests showed

- The repair worked after all of 800 random edits on two cages: extruding with side faces cut any
  which way, and splitting, turning and merging edges. It usually took one or two cuts and a few
  milliseconds. A typical edit left 99% of the checkerboard as it was, with its cells and its paint.
  The worst one left 79%.
- All 12 triangle meshes became checkerboards, and so did 11 made-up ones with holes. The eight
  small ones of the 12 got 6 to 12 odd corners, and the four dense ones 20 to 78.
- About 1,000 random edits that cut their own side quads the right way, such as extrusions, insets
  and tunnels, kept the checkerboard without any repair.
- An extrusion usually adds four to six odd corners, as in 1A. Making an arm longer usually adds
  none.

### Good and bad

- Good: hexagons only, from any closed triangle cage, and edits stay local.
- Good: there are no face loops to plan. An arm can start from any triangle.
- Good: exact mirror images work like in 1A.
- Bad: Blender can't smooth triangle cages by itself, so it doesn't show the result live. This needs
  an editor of your own, or a script.
- Bad: cell size follows the cage's triangles, because all of them get the same number of rows.
- Bad: turning or splitting single edges adds about three odd corners each time. Extruding whole
  patches keeps the cage cleaner.

# Which base?

|                    | Quads (1A)                  | Triangles (2B)                           |
| ------------------ | --------------------------- | ---------------------------------------- |
| Feels like         | The modeling you already do | Adding pieces wherever you want          |
| A new row of faces | Runs around the whole model | Stays where you add it                   |
| Live in Blender    | Yes                         | No                                       |
| Stripes            | Follow the face loops       | Close around limbs, may wander elsewhere |
| Cell size          | Can be set per face loop    | Follows the cage's triangles             |
| Best for           | Planned shapes: veehiicuuls | Lumpy shapes: asteroids                  |
| Painting           | The same                    | The same                                 |

**It's the same idea underneath.** Give every edge of the cage an arrow, so that dark is on its
left. In a quad, opposite arrows have to point the same way. In a triangle, the three arrows have to
run in a circle. If every face manages that, the cage gives hexagons only, even if it mixes quads
and triangles. If not, there are two ways out: subdivide everything once, as 1A does, or cut a few
edges, as 2B does. Of the 21 test cages that mix both, 9 worked as they were, and the other 12 after
subdividing once.

**So you can switch at any time:**

- **From quads to triangles**: split every quad in four, then cut each one from its low to its high
  corner. All 86 test cages kept their odd corners. If all face loops have the same, even number of
  rows, the hexagons and their paint carry over one to one. The surface moves a little, because
  triangles are smoothed differently than quads: by at most a tenth of a cell on a typical model,
  and a third on the worst.
- **From triangles to quads**: join every dark triangle with its light partner. That gives quads
  with arrows, but no tidy face loops. So it's good for the canvas, and not for modeling.

# Tried and dropped

- **Small cells that find their own places**, without a coarse mesh first: 81% to 85% hexagons.
- **Automatic quads at full resolution**: 156 to 618 odd corners with about 2,000 quads.
- **One cell per vertex on a quad cage**, with every quad cut the best way: 98.3% to 99.3% hexagons
  on four models. 1A isn't harder, and gives 100%.
- **Zigzag rows in 1A**: letting the arrows of small rows alternate should make rows of hexagons
  follow the face loops. It added 16 to 48 odd corners, and the cells barely got rounder.
- **Joining triangles into quads first**, then using 1A, without making a checkerboard. It gave
  hexagons only, but dense meshes got 56 to 283 odd corners, and on tiny ones some hexagons touched
  themselves. 2B does better on both.
- **Relaxing toward one edge length** instead of toward equal size: triangles folded over.
- **Stripes through opposite sides in 1A**: they close too, but they leave the face loop, and some
  wind through the whole model first.
- **Copying paint to mirrored cells** instead of mirroring the pointer: 161 breaks in the lines of
  120 strokes.

# Suggested order

1. **1A with Blender and Aseprite**: a script that chooses the arrows and lays out the canvas, and
   the geometry nodes that build and color the hexagons. It's the quickest way to paint your own
   models.
2. **Painting on the model**, in an editor of your own. MeshModeler already comes close. Every
   approach can use the same tools.
3. **2B**, for shapes that should grow in any direction. It shares the canvas, the tools and the
   files with 1A.
4. **1B**, as a button for finished models whose cells are too uneven.

2A is the fallback for triangles. It takes the least work, and looks almost the same.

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
- [Hexagonal Global Parameterization of Arbitrary
  Surfaces](https://web.engr.oregonstate.edu/~zhange/images/HexParam.pdf): covers a surface with an
  almost regular hexagon pattern.
- [Blender's Dual Mesh
  node](https://docs.blender.org/manual/en/dev/modeling/geometry_nodes/mesh/operations/dual_mesh.html),
  for 2A.
