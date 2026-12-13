# Roadmap

Each stage should be finished and tested before the next one starts.

## Stage 1: engine (done)
- [x] Typed values, data trees with paths, list matching
- [x] Self-describing components and a searchable catalog
- [x] JSON graph format with validation (types, ports, cycles, duplicate wires)
- [x] CLI: run, list, search, describe, with `--json`
- [x] Test that every component produces what it declares

## Stage 2: a catalog that is hard to get wrong (done)
- [x] 29 components: math (add, subtract, multiply, divide, power, modulo, minimum, maximum, negate, absolute), sets (number, series, range), lists (sum, length, average, reverse, sort, list_item, shift), geometry (construct/deconstruct/move/midpoint/interpolate point, distance, line, line_length, divide_line)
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
- [ ] Tree operations (flatten, graft, simplify, path mapping)
- [ ] Item-count mismatch rules for list-mode inputs beyond the current strict single-item rule

## Stage 4: agents and a measurable claim
- [x] MCP server over the catalog and evaluator (`knotwork-mcp`: search_components, describe_component, list_components, validate_graph, run_graph; speaks both the 2026-07-28 and earlier protocol revisions)
- [~] Benchmark (tasks, scorer, protocol and two results are in `bench/`): given a task description, how often does an agent pick the correct components using the catalog, compared with free-text generation? Publish the method and the numbers, including bad ones.

## Stage 5: reach
- [x] WASM build
- [x] Minimal browser viewer (`web/`: sliders, component search, rotatable view of points and lines)
- [x] Publish the demo as a web page (GitHub Pages, deployed by `.github/workflows/pages.yml`)
- [ ] glTF export

## Open questions
- **Geometry.** A full B-rep kernel (NURBS, booleans, fillets) is a very large project. Options are to stay with points, lines, polylines and meshes, to bind an existing kernel, or to wait for a Rust one to mature.
- **Compatibility.** Importing graphs from other visual programming tools is not planned until the engine is stable.

- Done: `finger_rectangle` (finger-jointed panels for boxes cut from sheet). Still open: text and engraving (needs font outlines), slots and hinges, nesting several parts onto a sheet.
