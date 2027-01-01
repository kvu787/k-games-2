# Description

This repo will contain some of the games I make.

I plan to develop the latest versions of Veehiicuul and Automatou in here.

# Motivation

This repo aims to minimize dependencies on things like game engines and UI frameworks like Unreal,
Unity, Godot, WPF, Dear ImGui, SDL, Electron, etc.

This decision was primarily motivated by my experience working with those dependencies, but here are a summary of the reasons:

- Agents are now good enough to help me handle the significantly increased learning and development burden of using lower-level APIs.
- Maintain precise control over window behavior, input latency, vsync behavior.
- Avoid memory performance issues and frametime spikes caused by garbage collection.
- Reduce annoying bugs and quirks caused by dependencies.
- Reduce opinionated workflows and fundamental design decisions that I don't like that are imposed by dependencies.
- Reduce maintenance burden, bugs, churn, etc introduced by new versions of dependencies that don't benefit my specific usage.
- Make it easier to configure a non-disruptive agent workflow.
- Make it easier to understand concepts and code that I am interested in and/or that are relevant to my usage.
- Achieve consistent frametimes of 0.5 milliseconds or less.
- Use a simple custom pixel font and GUI that is GPU-accelerated.
- Use a minimally buffered input-to-display pipeline to minimize input latency.
- Implement an always-on just-in-time frame pacer that uses Nvidia Streamline Reflex or other vendor-specific APIs for optimal latency and pacing.
- Experiment with a primarily Rust stack.

# Operating system (OS) layering

I like to mentally organize the OS code in this repo into these layers:

- Layer 1:
  - This covers all the stuff that implements L2.
  - It includes windows-bindgen, windows-rdl, generate-gameinput-bindings,
    generate-windows-bindings, and possibly other stuff.
  - Programs and libraries should not directly use this layer.
    - If they need to use L1, then that functionality should be implemented in L2 and they should
      use it via L2.
    - The motivation for this is to have L2 expose a fairly safe and ergonomic interface while
      keeping the tricky, unsafe, messy, etc parts in L1.
- Layer 2:
  - This is the lowest-level interface to the OS and underlying hardware that all programs and
    libraries should use.
  - It includes windows-bindings-raw, gameinput-bindings-raw, windows-core, and possibly other
    stuff.
  - If we were to use C/C++ instead of Rust:
    - Pretty much all of the OS stuff we would use is already written to work directly with C/C++.
    - We would simply download headers and library binaries for or get it from predefined
      locations that ship with the OS.
    - So, there wouldn't be an L1, and L2 would be provided for us via external dependencies.
- Layer 3:
  - These are abstractions and helpers built atop Layer 2
  - Example: I plan to write a function that covers some initialization code in both create-window
    and spin-car.

In the future, there will be stuff in L1 and L2 to facilitate use of Nvidia Streamline and Reflex,
AMD Radeon Anti-Lag, and Intel XeLL to implement optimal just-in-time frame pacing.

# License

- This repo is free software under the GNU General Public License, version 3 or (at your option) any later version.
- SPDX license identifier = `GPL-3.0-or-later`
- See [LICENSE](LICENSE)
