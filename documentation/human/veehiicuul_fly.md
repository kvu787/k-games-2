# Description

Veehiicuul Fly is a first/third-person vehicle flying game that I am currently prototyping.

(FYI, I will refer to my existing 3/4 overhead perspective Veehiicuul game series as Veehiicuul
Drive or VD.)

I was inspired to investigate this genre after playing and enjoying Ace Combat 8. Interestingly,
I played Ace Combat 7 several years ago, and I played AC7 again after playing AC8, and I didn't
get the same inspiration from AC7. I think there is something about physics or control feel of
AC7 that isn't as enjoyable, but I'm not sure. Investigating and getting this "feel" right is
crucial to making my own flight game fun.

I have also played Everspace 1 and 2, and I don't want that control feel.

One must-have from AC8 is using a yaw/pitch/roll control model with a weak yaw - basically jet
fighter control physics. If I remember correctly, Everspace has stronger yaw. Having strong yaw and
pitch leads to a "point to where you want to fly"-style control approach, which I find less
interesting and fun.

I did a direct comparison between AC7 and AC8 using the base (no part upgrades) F/A-18 and F-22. I
definitely liked AC8 and didn't like AC7. Also, I used these settings:

- G-SYNC = on
- NVCP frame rate limit = 100
- Low latency mode = Ultra

From what I read online, AC7 uses lighter feeling physics while AC8 uses heavier, which corresponds
to what I felt.

There are many flying games or games that have flight in them that could be worth checking out.

# Design

I call this a 4 degrees of freedom (4DOF) flying game because it has yaw, pitch, roll, and
forward/backward movement.

For the camera, I considered using a model in which you are flying a volume-less point around
instead of a typical 3d object to avoid issues with the object blocking your view in third-person
or not being able to fully see the extents of your vehicle in first-person. However, I think using
a point with no vehicle model feels too abstract.

To work around the camera issues with a vehicle model, I will experiment with using "first class"
camera controls. This means instead of just a single button to cycle between different camera
perspectives like in Ace Combat, I will try these things:

- Player-configurable arbitrary camera positions you can place around the vehicle.
- "Security camera" style views that you can persist on the HUD and assign to different cameras.
- Hold down the d-pad or face buttons to instantly change the main view to different cameras.

Ace Combat also provides a free-look camera via the right stick, but I don't think this is enough.
For example, I'm not sure how this would work if you're piloting a very large ship with strange
dimensions or interior sections. Also, I don't want an analog stick to be reserved for free-look.
Also, I find the free-look to be too slow, which is why I will experiment with instant camera looks
and persistent camera views.

The camera projection will be perspective instead of orthographic, so this will require changes
in the existing Veehiicuul code.

The only analog controls will be analog left and right stick for these reasons:

- Nintendo Switch controllers don't have analog triggers.
- This is more ergonomic for mobile controls.
- More engineering goes into improving and perfecting the hardware of gamepad analog sticks
  compared to gamepad analog triggers.

Example input map:

- Left stick left/right: Roll
- Left stick up/down: Pitch
- Right stick left/right: Yaw
- Right stick up/down: Thrust

Like Veehiicuul, Veehiicuul Fly will be movement-only and will not have player-initiated combat.
This means that the player won't be shooting or ramming anything, but things may be shot at the
player that must be evaded. The reason I don't want player combat in Veehiicuul is that it
distracts the player from optimal driving/flying, which is a mechanic dichotomy that I don't like.
When a game has both movement and combat, the player has to track, analyze, and predict many more
things at once than when a game only has movement. I want a very focused experience.

## Terrain

- Since there isn't really an "up" direction in this world, there isn't a terrain ground plane.
- All surfaces will be solids.
  - No zero-thickness surfaces to avoid issues.
  - This is basically like a collection of asteroids.
  - This means that you could have a non-zero-thickness slab of terrain.
  - However, you can't have zero-thickness mesh of terrain that is often used in games that have
    a conventional ground vs sky.
  - This terrain rule should also sidestep the issue of having to create a tool that automatically
    stitches different terrain patches, because there won't be terrain patches because they'll all
    be solid meshes.
  - This kind of terrain is very well suited to a catmark and loop subdivision workflow.

Currently, terrain is the main blocker I need to figure out.

I need a way to build terrain that is:

1. Easy to build smooth surfaces and solids out of
2. Easy to "paint" the resulting meshes in a visually pleasing way

Painting combined with smooth "blending" between vertices/faces is an option that can work with
existing catmark or loop subdivision or arbitrary topology, but I like keeping the discreteness
of having each face a solid color.

Catmark subdivision or surfaces that are a mostly square grid aren't ideal to paint because you
get unpleasant jaggedness along diagonals. Loop subdivision may have the same issue, but I need
to check.

If the surface is all one color, then existing topologies work. The tricky part is adding the
ability to paint a surface.

My earlier experiements with stitching catmark subd patches are an option, but they were unpleasant
to work with. Some kind of painting-like workflow would be much better.

Another option is taking an existing smooth surface/solid and simply cutting out sections of it
with Blender's knife tool, and then coloring those sections. However, this is still not as good
as a painting-like workflow.

Currently, the most promising approach would be a new subdivision algorithm or similar workflow
that produces a smooth-enough surface/solid that is entirely composed of hex pieces. With that, we
can apply the hexel painting workflow from a 2d hexel grid painter.

## Lighting and shaders

- I'm not sure if the half-sphere, view-dependent properties of SimplePaint will work with this
  kind of game.
- One thing to try is to change Simple Paint so that it covers the whole sphere and not do any
  warping.
- This is another simple setup to try out:
  - One directional light representing sunlight
  - Ambient lighting using sphere map:
    - Color map
      - Facing upward	= Light sky blue
      - Facing sideways	= Muted blue-gray
      - Facing downward	= Darker, warm gray
    - Shader calculation:
      - Take the dot product between the surface normal and the world up vector to get [-1, 1] floating-point value
      - Use that value to interpolate between the three colors, resulting in a smooth gradient

## Perspective

I like being able to easily see and admire character, vehicle, building, etc models while playing
the game without having to switch to a separate photo or gallery mode. Unlike a 2d thing, it's not
really possible to see the entirety of a 3d model without rotating it around, unless you do some
kind of projection into 2d like a globe map projection which I don't like. So that's an inherent
limitation. However, for real-life model enthusiasts and collectors, most including me are happy
with a scaled down model that is on a continuously rotating or rotatable platform that is viewed
from a roughly 3/4 overhead perspective. This is perfectly suited to Veehiicuul Drive in which
the player-controlled model is viewed from that exact perspective and naturally rotates as it
turns. I can also add a camera rotation control to VD so that you can see all the sides of models
in the environment.

Note that this still has the inherent limitation that the underside of the model isn't easily
viewable. In the real world, this is somewhat tough to workaround because you'd need some kind of
spherical display case and harness for the model that can rotate arbitrarily. Ideally, you would
be able to magically suspend the model in mid-air and rotate it arbitrarily. This is trivial
for a gallery mode computer program. But even with a computer game, it's hard for me to imagine a
gameplay experience in which you regularly see all sides including the underside of a model during
regular play. Maybe if you have a 3d flying game with roll and a camera view with a fixed camera
rotation that would do it. I'll need to look into this further.

First-person perspective games are a bad match for this preference because you see very little of
the player model while playing. Third-person games are better but still not ideal because you
mostly only see the back of the player model.

Currently, I think that third-person is the best compromise for VF, although I'm still open to
exploring alternatives. A big part of why I think this is that the third-person person experience
in Ace Combat 8 is good enough to me.
