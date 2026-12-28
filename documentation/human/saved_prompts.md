# cleanup

```
delete every <repo> <agent> session, branch, and worktree except for:
- Item 1
- Item 2
- Item 3
```

delete every k-games-2 claude session except for this one and "Simplify blender addon"

# hextopo prompt

read documentation\veehiicuul_fly.md to get a sense for what I'm trying to do.

also, you may refer to these repos for veehiicuul stuff and 3d models I've made:

* "C:\Users\K\Repository\k-games-1"
* "C:\Users\K\Repository\SimplePaintShaders"
* "C:\Users\K\Repository\TriangleTT"
* "C:\Users\K\Repository\Veehiicuul"
* "C:\Users\K\Repository\Worlds
* "C:\Users\K\Repository\ZoomTracks"

don't just copy my 3d models to use as examples. you may use them as inspiration, but you should come up with your own models that make for the best examples for whatever you're trying to do.

then, i want you to come up with approaches to a 3d modeling workflow that results in smooth models with an entirely or mostly hex cell topology. come up with approaches in these classes:

1. Start with quad-focused solid/surface edit cage that will be somehow computed into a smoother mesh via subdivision
2. Start with tri-focused solid/surface edit cage that will be somehow computed into a smoother mesh via subdivision

by "quad-focused" and "tri-focused", i mean _something like_ catmark and charles loop subdivision workflows. note that i don't mean _exactly like_ catmark and charles loop subdivision workflows because i don't want to restrict you from coming up with changes or improvements to existing workflows. the whole point is to develop an intuitive and ergonomic end to end workflow to produce hex topo solids and surfaces. the point _is not_ to maintain strict compatibility with existing workflows, tools, algorithms, etc.

additional requirements:

- you must support a "3d painting workflow", as in being able to easily assign colors to the 3d model in some kind of 3d viewer
- it is unnecessary to support a "2d painting workflow"
  - what i mean by this is it is not necessary to support a workflow in which you unwrap the 3d mesh in to a flat 2d representation and then paint that
  - only the "3d painting workflow" must be supported
- it would be nice to be able to easily adjust the "resolution" of the resulting hex topology
- it would be nice to have this whole workflow be fully realtime and non-destructive
  - so you can easily adjust the user-authored edit cage, paint cells, adjust resolution, etc at anytime and have it update in realtime
- it is unnecessary to support any kind of "sculpting modeling workflow"

do the core logic/architecture for each approach, not the implementation details. you may use this machine, but don't be disruptive to my active usage, so don't launch any gui programs.

****************************************************************************************************

I'm going to leave this machine unlocked and idle. Ensure that you test/validate in a way that is as close as possible to real human usage.

****************************************************************************************************
