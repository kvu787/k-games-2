# Description

Veehiicuul Drive is a driving game with purely 2D mechanics racing game paired with 3D visuals.

# Creative decisions

VD makes several key creative/design decisions to facilitate the building experience I want. This
section lists and explains the motivations for these decisions.

None of these decisions are "hard requirements". They can be easily changed to player preference.

## 2D-only mechanics

## 2D-only ground

## Models must be 3D

## No elevation

## Fixed camera pitch and rotation

## No first- or third-person perspective

## No lighting

## No shadows

## Unlit and Simple Paint shaders only

## No interiors

## No "free look" mode

## Use filled closed NURBS curves for the ground plane

## Mostly exact-pixel GUI

# Old description

The following is a succinct and accurate description of the game. This is especially helpful to provide to AI tools, because they often assume additional features and complexity that are inaccurate.

Zoom Tracks is a purely 2D racing game with a 3/4 overhead visual presentation. All physics, collision, movement, steering, and gameplay calculations occur on a flat 2D plane. The environment is completely static and can be represented by a flattened 2D image. The vehicle is the only moving and rotating visual element and may be rendered as a 3D mesh purely for appearance. When the vehicle is rendered in 3D, it uses a stylized unlit shader. Alternatively, the game can be fully visually represented with 2D shapes on a 2D plane. There is no elevation, 3D physics, dynamic lighting, shadows, foreground occlusion, or other moving world elements.
