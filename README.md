# knotwork

**[Try it in your browser](https://sanatladkat.github.io/knotwork/)** (no install, no account)

[![A drilled bracket built from nodes and drawn in the browser](docs/bracket.png)](https://sanatladkat.github.io/knotwork/)

**Grasshopper-style node graphs, open source, in a browser tab.** A small node-graph engine for visual programming, written in Rust and built so that **choosing the right component is not a guess**. It borrows the model of nodes, wires and data trees that Grasshopper made familiar, but it is standalone: it does not use, load or require Rhino or Grasshopper.

> Status: early prototype. It runs graphs of 94 components from a JSON file: math (including trigonometry, remap and clamp), lists and logic that work on any type (including sort by key and remove duplicates), trees (graft, flatten, partition, flip, pick a branch, clean empty branches), vectors (add, scale, dot, cross, normalise, move a point along one), smooth curves (exact arcs in the XY, XZ or YZ plane, spirals and helices, curves through points, length, equal division, closest point, split, offset, turn into an outline for extrude or revolve; by the `brepkit-math` crate), lofted surfaces (a smooth skin through curves, point on surface, grid of points, area), solid bodies (box, cylinder, sphere, extrude or revolve a flat outline, move, union, difference, intersection, volume, bounds; the solid kernel is the `brepkit` crate), and geometry otherwise limited to points, lines and flat polygons (grids, circles, rotate, scale, divide, measure, offset a polygon, finger-jointed panels for sheet-cut boxes). There is an MCP server for agents, a browser demo, and a benchmark with two small results (see `bench/`). There are no mesh values yet (a mesh is only made to draw a solid or surface), surfaces come only from lofting (no trimming, no surface-solid operations), curves are single NURBS curves (no joining, no curve-curve intersection, offsets only for smooth planar curves), and solids come from basic shapes, extruded or revolved straight-edged outlines, and booleans (no fillets, shells or file export), so it cannot do most real Grasshopper-style work. See [ROADMAP.md](ROADMAP.md).

## Why

In visual scripting tools, a big hurdle for designers is not wiring nodes together. It is knowing which of hundreds of components and plugins does the job, and how it treats lists and data trees. AI assistants that build such graphs often pick components that don't exist or do something different from what was asked.

knotwork tries a different approach:

- Every component **describes itself**: id, plain-language description, the words people use for the task, typed inputs and outputs, defaults.
- The catalog is **searchable by task**: `knotwork components search divide evenly` finds `range`.
- The catalog is the **only** set of components that exist, so a human or an agent can't name one that isn't there.
- Wires are **type-checked** before anything runs, and every error names the node and port.
- A test checks that **every component produces exactly what it declares**.

## Install

Download a build for Linux, Windows or macOS (Apple silicon) from the [Releases page](https://github.com/sanatladkat/knotwork/releases). Each archive holds two programs, `knotwork` (command line) and `knotwork-mcp` (agent server), plus the example graphs. No Rust needed.

```sh
knotwork components search divide evenly
knotwork run examples/hello.json
```

Or build from source (Rust, edition 2024): the commands in the next section.

## Try it from source

Requires Rust (edition 2024).

```sh
cargo run -p knotwork-cli -- components search divide evenly
cargo run -p knotwork-cli -- components describe range
cargo run -p knotwork-cli -- run examples/hello.json
cargo run -p knotwork-cli -- run examples/hello.json --json
cargo run -p knotwork-cli -- run examples/polyline_stats.json
cargo run -p knotwork-cli -- run examples/filter_points.json
```

`examples/hello.json` builds six points along a line, measures each one's distance from the origin, and draws a line from the origin to each:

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

## Use it from an agent

`knotwork-mcp` is a standard MCP server over stdio, with no arguments and no network access. Add it to any MCP client that supports stdio servers. Most take a config like this (use the real path to the program):

```json
{
  "mcpServers": {
    "knotwork": { "command": "/path/to/knotwork-mcp" }
  }
}
```

Then ask your agent for something that needs a graph, for example: *"Using knotwork, make a row of 8 points 2 apart and raise each one by its distance from the first."* The server tells the agent how to work: search the catalog, read the ports, build a graph, validate it, run it. To check it by hand:

```sh
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}' | knotwork-mcp
```

To build it yourself: `cargo build --release -p knotwork-mcp`, and the program is `target/release/knotwork-mcp`.

Tools: `search_components`, `describe_component`, `list_components`, `validate_graph`, `run_graph`.

## Browser demo

Try it: https://sanatladkat.github.io/knotwork/

The engine compiles to WebAssembly and the page runs the same tools an agent uses.

```
rustup target add wasm32-unknown-unknown
sh web/build.sh
python -m http.server -d web 8000   # then open http://localhost:8000 (the landing page) or http://localhost:8000/app.html (the demo)
```

Pick an example (14 of them: a fan of ribs, stairs, an attractor-driven facade, a spiral stair, a laser-cut name plate, a flat-pack box with finger joints, a drilled bracket, curved ribs, a lofted tower, a turned vase, a grid read as rows and as columns, a washer, a donut and a spiral of beads) and drag its sliders (every `number` node is one). Search for a component to add it, then connect it with the dropdowns on its card: each input can be a typed value or wired to another node's output. Each node shows its own result, and a "show" tick draws its points and lines. Drag the view to rotate it. Errors appear as a banner on the picture, which keeps the last good result. The "Describe it" box turns a request into a prompt you paste into any AI assistant (the prompt carries the catalog, so nothing is invented), then checks the answer you paste back and tells you exactly what is wrong. No account or key is involved. "Share link" copies a link that opens the same graph and the same drawn nodes, with no file to send. "Embed code" copies an iframe snippet that puts the model on another page with just its sliders and the 3D view. A node shows a warning when its inputs are lists of different lengths (the shorter list repeats its last item), when one plain list is reused in every branch of a tree, or when an input is empty so nothing is produced. Trees whose branches do not line up fail with a message that lists each input's branches and says how to fix it. The "Download SVG" button writes the visible lines as a cut file in millimetres (joined into closed paths), so the name plate can go straight to a laser cutter. The graph's JSON is under "advanced".

## Built to be cheap for agents

Agents pay for every word a tool returns and for every retry, so the tools are written to be short:
- `describe_component` returns a four-line plain-text summary (about a quarter of the size of the full JSON for `range`; the full JSON stays available as structured data).
- `search_components` returns one line per hit with the ports in it, so a describe call is often not needed.
- Run results are compact JSON, and long lists are cut with a note.
- A wrong port name gets an error that lists the ports that do exist, so one retry is enough. Unknown components get the nearest real names.

The second benchmark found that retries are where the effort goes (agents without search used about 2.6 times more tool calls), which is why the errors carry the fix.

## Does the catalog help an agent?

Two small benchmarks. On 16 basic tasks, agents given only the graph format got 5 right (invented names, guessed ports) and agents with catalog search got 16. On 10 design-style tasks, agents that could run graphs and read the error messages got 10 right, as did the catalog agents, but needed about 2.6 times more tool calls. So a self-describing runner already prevents most mistakes; search makes it cheaper. Details and flaws: [bench/README.md](bench/README.md).

## Layout

| Crate | What it holds |
|---|---|
| `knotwork-core` | values, data trees, the component trait, the searchable catalog, the graph format and the evaluator |
| `knotwork-components` | the standard components and the tests that keep them honest |
| `knotwork-mcp` | an MCP server (stdio): agents search the catalog, then validate and run graphs |
| `knotwork-wasm` | the engine and agent tools as WebAssembly, used by the page in `web/` |
| `knotwork-bench` | scores agent-written graphs against hand-checked answers (see `bench/`) |
| `knotwork-cli` | the `knotwork` command line, with `--json` output for scripts and agents |

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how list matching and data trees work.

## Contributing

Issues and ideas are welcome, especially from people who use Grasshopper or similar tools: which component did you struggle to find?
