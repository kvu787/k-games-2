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
- Experiment with a primarily Rust stack.

# License

- This repo is free software under the GNU General Public License, version 3 or (at your option) any later version.
- SPDX license identifier = `GPL-3.0-or-later`
- See [LICENSE](LICENSE)
