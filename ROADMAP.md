# Roadmap

The stages are a rough order, not a gate: items are ticked only when they are done and tested, and later stages may start while earlier ones still have open items.

## Stage 1: engine (done)
- [x] Typed values, data trees with paths, list matching
- [x] Self-describing components and a searchable catalog
- [x] JSON graph format with validation (types, ports, cycles, duplicate wires)
- [x] CLI: run, list, search, describe, with `--json`
- [x] Test that every component produces what it declares

## Stage 2: a catalog that is hard to get wrong (done)
- [x] The first 29 components (the catalog has grown since): math (add, subtract, multiply, divide, power, modulo, minimum, maximum, negate, absolute), sets (number, series, range), lists (sum, length, average, reverse, sort, list_item, shift), geometry (construct/deconstruct/move/midpoint/interpolate point, distance, line, line_length, divide_line)
- [x] Branch-mode components that take a whole list, with strict rules for the other inputs
- [x] The way each component treats lists and trees is stated in `describe` and checked by tests
- [x] Search: whole-phrase keyword matches, plural tolerance, short words ignored; "did you mean" for unknown components

## Stage 3: general-purpose building blocks
Visual programming tools are broad, so this stage widens the engine and the catalog together. The catalog stays the rule: nothing is added without a description, keywords, typed ports and a test.
- [x] Generic ports and list components that work on any value type: length, reverse, list_item, shift, take, merge, cull_pattern, repeat
- [x] Logic: larger_than, smaller_than, equals, and, or, not, if
- [x] Trigonometry, remap, clamp; grid and circle point sets; rotate and scale about a point
- [x] Vectors: make, split, between points, add, scale, length, unit, dot, cross, move a point along one (written `{"vector": [x, y, z]}` so they are never confused with points)
- [ ] Planes; general transforms
- [x] Decision: do not write a geometry kernel. Wrap existing Rust crates behind catalog components, so each one still has a description, typed ports and tests. First one: `offset_polygon`, on the `i_overlay` crate (adds about 230 KB to the WebAssembly file, 208 KB gzipped in total).
- [ ] More flat geometry from the same crate: union, difference, intersection; Voronoi and Delaunay; tiling
- [ ] Polylines and simple meshes
- [ ] Text components
- [x] Tree operations: flatten, graft, partition, flip, tree branch, clean tree, plus warnings for lists reused across branches and for empty inputs
- [ ] Simplify and path mapping
- [ ] Item-count mismatch rules for list-mode inputs beyond the current strict single-item rule

## Stage 4: agents and a measurable claim
- [x] MCP server over the catalog and evaluator (`knotwork-mcp`: search_components, describe_component, list_components, validate_graph, run_graph; speaks both the 2026-07-28 and earlier protocol revisions)
- [~] Benchmark (tasks, scorer, protocol and two results are in `bench/`): given a task description, how often does an agent pick the correct components using the catalog, compared with free-text generation? Publish the method and the numbers, including bad ones.

## Stage 5: reach
- [x] WASM build
- [x] Browser demo (`web/app.html`): sliders, component search, rotatable view of points, lines, curves, solids and surfaces, share links, and a "Describe it" box that builds a prompt for any assistant
- [x] Publish the demo as a web page (GitHub Pages, deployed by `.github/workflows/pages.yml`)
- [x] Landing page (`web/index.html`) and an embed mode (`&embed=1`) that puts a model with its sliders in an iframe
- [ ] glTF export
- [ ] Choose which sliders an embed shows

## Stage 6: solids, curves and surfaces
- [x] Solids on the `brepkit` kernel: box, cylinder, sphere, move, union, difference, intersection, volume, bounds
- [x] Extrude and revolve a flat outline; turn a curve into an outline
- [x] Curves: exact arcs in the XY, XZ or YZ plane, curves through points, spirals, length, equal division, closest point, split, offset
- [x] Lofted surfaces: point on surface, grid of points, area
- [ ] Fillets and shells
- [ ] Curve joining and curve/curve intersection (the kernel does not have them)
- [ ] Solid export (STEP or a mesh format)

## Open questions
- **Geometry.** The decision was to bind an existing kernel instead of writing one, and `brepkit` does that for solids. What it lacks (see Stage 6) is the main limit on what the demo can model.
- **Compatibility.** Importing graphs from other visual programming tools is not planned until the engine is stable.

## Fabrication
- [x] `finger_rectangle`: finger-jointed panels for boxes cut from sheet. The flat-pack box example adds a lid and a kerf setting. SVG download in millimetres
- [ ] Text and engraving (needs font outlines)
- [ ] Slots and hinges
- [ ] Nesting several parts onto a sheet
