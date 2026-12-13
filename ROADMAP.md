# Roadmap

Each stage should be finished and tested before the next one starts.

## Stage 1: engine (done)
- [x] Typed values, data trees with paths, list matching
- [x] Self-describing components and a searchable catalog
- [x] JSON graph format with validation (types, ports, cycles, duplicate wires)
- [x] 10 starter components: number, series, range, add, subtract, multiply, divide, construct_point, distance, line
- [x] CLI: run, list, search, describe, with `--json`
- [x] Test that every component produces what it declares

## Stage 2: a catalog that is hard to get wrong
- [ ] More components (lists, vectors, transforms, polylines, simple meshes)
- [ ] List-access components (sum, length, sort, shift)
- [ ] Documented tree behaviour per component, checked by tests
- [ ] Better search (synonyms, "did you mean")

## Stage 3: agents and a measurable claim
- [ ] MCP server over the catalog and evaluator
- [ ] Benchmark: given a task description, how often does an agent pick the correct components using the catalog, compared with free-text generation? Publish the method and the numbers, including bad ones.

## Stage 4: reach
- [ ] WASM build
- [ ] Minimal browser viewer
- [ ] glTF export

## Not planned
A full B-rep geometry kernel, NURBS or booleans. These are large projects of their own.
