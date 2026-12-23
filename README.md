<h1 align="center">knotwork</h1>

<p align="center">
  <b>Grasshopper-style node graphs, open source, in a browser tab.</b><br>
  Build parametric models from nodes and wires. Every number becomes a slider. No install, no account.
</p>

<p align="center">
  <a href="https://sanatladkat.github.io/knotwork/app.html"><b>Open the demo</b></a> ·
  <a href="https://sanatladkat.github.io/knotwork/">Landing page</a> ·
  <a href="https://github.com/sanatladkat/knotwork/releases">Download</a> ·
  <a href="ROADMAP.md">Roadmap</a>
</p>

<p align="center">
  <a href="https://github.com/sanatladkat/knotwork/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/sanatladkat/knotwork/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="https://github.com/sanatladkat/knotwork/releases"><img alt="Release" src="https://img.shields.io/github/v/release/sanatladkat/knotwork?style=flat-square"></a>
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-b84a2c?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs in the browser with WebAssembly" src="https://img.shields.io/badge/runs%20in-WebAssembly-654ff0?style=flat-square&logo=webassembly&logoColor=white">
  <img alt="111 components" src="https://img.shields.io/badge/components-111-2563eb?style=flat-square">
</p>

<p align="center">
  <a href="https://sanatladkat.github.io/knotwork/app.html"><img src="docs/readme/hero.gif" alt="Dragging the sliders of a drilled bracket: the plate resizes round the hole and the post" width="760"></a>
</p>

## What it is

A small node-graph engine written in Rust. It uses the model Grasshopper made familiar (nodes, wires, data trees) but stands alone: it does not use, load or need Rhino or Grasshopper. The whole engine compiles to WebAssembly (about 2 MB), so a graph runs in the page, on the visitor's machine, with nothing to install and no server.

**Try this first:** open the demo, pick **bracket**, and drag `hole_radius`. The plate resizes round the hole and the post.

<table>
<tr>
<td width="50%"><img src="docs/readme/revolve.jpg" alt="A donut turned from a circle and cut open" width="100%"><br><b>Revolve</b> · spin a circle, then cut it open</td>
<td width="50%"><img src="docs/readme/loft.jpg" alt="A tower lofted through curves" width="100%"><br><b>Loft</b> · curves become a surface</td>
</tr>
<tr>
<td width="50%"><img src="docs/readme/make.jpg" alt="Flat panels with finger joints for a laser cutter" width="100%"><br><b>Make</b> · flat parts for a laser cutter</td>
<td width="50%"><img src="docs/readme/spiral.jpg" alt="A spiral of beads" width="100%"><br><b>Generate</b> · a spiral of beads from a handful of numbers</td>
</tr>
</table>

## What is different

Choosing the right component is the hard part of visual scripting, so knotwork makes it hard to get wrong:

- **Every component describes itself.** Id, plain-language description, the words people use for the task, typed inputs and outputs, defaults.
- **The catalog is searchable by task.** `knotwork components search divide evenly` finds `range`.
- **The catalog is the only set of components that exist.** A person or an AI agent cannot name one that is not there, and a near miss gets the closest real names.
- **Wires are type-checked before anything runs**, and every error names the node and port.
- **A test checks that every component produces exactly what it declares.**

## Things you can do

- **Play in the browser.** 17 examples, a slider for every number, drag to rotate. [Open the demo](https://sanatladkat.github.io/knotwork/app.html).
- **Share a model.** "Share link" copies a link that opens the same graph. No file to send.
- **Put it on your own page.** "Embed code" copies an iframe snippet that shows the model with just its sliders and the 3D view.
- **Cut it.** "Download SVG" writes the lines as a cut file in millimetres, ready for a laser cutter.
- **Script it.** The `knotwork` command line runs a JSON graph and prints the results, with `--json` for scripts.
- **Let an agent drive it.** `knotwork-mcp` is an MCP server: the agent searches the catalog, then validates and runs graphs.

## Install

Download a build for Linux, Windows or macOS (Apple silicon) from the [Releases page](https://github.com/sanatladkat/knotwork/releases). Each archive has two programs, `knotwork` (command line) and `knotwork-mcp` (agent server), and the example graphs. No Rust needed.

```sh
knotwork components search divide evenly
knotwork components describe range
knotwork run examples/hello.json
```

To build from source you need Rust (edition 2024): `cargo run -p knotwork-cli -- run examples/hello.json`.

<details>
<summary><b>A graph is just JSON</b> (the file behind <code>examples/hello.json</code>)</summary>

It builds six points along a line, measures each one's distance from the origin, and draws a line from the origin to each:

```json
{
  "nodes": [
    { "id": "xs", "component": "range", "inputs": { "from": 0, "to": 10, "steps": 5 } },
    { "id": "pt", "component": "construct_point", "inputs": { "y": 3 } },
    { "id": "origin", "component": "construct_point" },
    { "id": "dist", "component": "distance" },
    { "id": "seg", "component": "line" }
  ],
  "wires": [
    { "from": "xs.values", "to": "pt.x" },
    { "from": "pt.point", "to": "dist.a" },
    { "from": "origin.point", "to": "dist.b" },
    { "from": "origin.point", "to": "seg.start" },
    { "from": "pt.point", "to": "seg.end" }
  ]
}
```
</details>

## Use it from an agent

`knotwork-mcp` is a standard MCP server over stdio, with no arguments and no network access. Add it to any MCP client that supports stdio servers:

```json
{ "mcpServers": { "knotwork": { "command": "/path/to/knotwork-mcp" } } }
```

Then ask for something that needs a graph, for example: *"Using knotwork, make a row of 8 points 2 apart and raise each one by its distance from the first."* The server tells the agent how to work: search the catalog, read the ports, build a graph, validate it, run it. Tools: `search_components`, `describe_component`, `list_components`, `validate_graph`, `run_graph`.

The tools are written to be short, because agents pay for every word and every retry: one-line search hits that include the ports, a four-line component summary, compact results, and errors that list the ports that do exist so one retry is enough.

**Does the catalog help?** Two small benchmarks. On 16 basic tasks, agents given only the graph format got 5 right and agents with catalog search got 16. On 10 design-style tasks, agents that could run graphs and read the errors got 10 right, as did the catalog agents, but needed about 2.6 times more tool calls. So a self-describing runner prevents most mistakes, and search makes it cheaper. Details and flaws: [bench/README.md](bench/README.md).

## What it can and cannot do yet

It is an early prototype with **111 components**: math (trigonometry and its inverses, rounding, remap, clamp, snap to a module), lists and logic that work on any type (including tally), data-tree tools (graft, flatten, partition, flip, pick a branch), vectors, smooth curves (arcs in any axis plane, spirals, curves through points, offsets, outlines), lofted surfaces, solids (box, cylinder, sphere, extrude, revolve, move, union, difference, intersection, volume), flat polygons (area, centroid, offsets), circle packing, sheet nesting and finger-jointed panels for sheet-cut boxes. Curves and solids use the `brepkit-math` and `brepkit` crates.

Not there yet: mesh values, trimmed surfaces, joining curves or intersecting them, fillets, shells, and file export other than flat SVG. Round shapes are drawn as polygons. So it cannot do most real Grasshopper-style work today. [ROADMAP.md](ROADMAP.md) says what comes next.

## Contributing

The easiest way in is one small component: a Rust function with a description, keywords, typed ports and a test. [CONTRIBUTING.md](CONTRIBUTING.md) walks through it, and the [good first issues](https://github.com/sanatladkat/knotwork/labels/good%20first%20issue) are sized for it. If you use Grasshopper or a similar tool, a note on which component you struggled to find is just as useful.

## Under the hood

| Crate | What it holds |
|---|---|
| `knotwork-core` | values, data trees, the component trait, the searchable catalog, the graph format and the evaluator |
| `knotwork-components` | the standard components and the tests that keep them honest |
| `knotwork-mcp` | the MCP server |
| `knotwork-wasm` | the engine and agent tools as WebAssembly, used by the page in `web/` |
| `knotwork-bench` | scores agent-written graphs against hand-checked answers |
| `knotwork-cli` | the `knotwork` command line |

How list matching and data trees work: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). To run the browser build locally: `rustup target add wasm32-unknown-unknown`, `sh web/build.sh`, then `python -m http.server -d web 8000`.
