# Benchmark: does the catalog help an agent?

The claim to test: an agent that can search and read the catalog writes graphs that run and give the right answer more often than an agent that writes graphs from memory.

## Tasks

`tasks.json` holds 16 small tasks. Each has a plain-language prompt, the values a correct graph must produce, and a reference graph. The expected values were worked out by hand; a test checks that every reference graph reproduces them, so the scorer and the engine agree with the arithmetic.

## Arms

Run each task in a fresh agent session, once per arm, same model for both.

- **Free text.** The agent gets the prompt and the graph file format (the JSON shape in the README), and nothing else. No catalog, no tools.
- **Catalog.** The agent gets the same prompt and format, plus the `knotwork-mcp` server.

Both arms get this instruction: *"Write one graph as JSON. The final node must have the id `result`. Reply with the JSON only."* Save each reply as `<answers dir>/<task id>.json`.

## Scoring

```
cargo run -p knotwork-bench -- score bench/tasks.json answers/free_text
cargo run -p knotwork-bench -- score bench/tasks.json answers/catalog
```

Each answer is put in the first bucket that applies: `missing`, `unreadable` (not a graph file), `hallucinated` (names a component that does not exist), `invalid` (fails validation or the run), `wrong` (runs, wrong values), or `correct`. The first output port of the `result` node is read; its branches are joined in order.

## Limits

16 tasks is small, so report counts, not percentages, and repeat runs before drawing conclusions. The tasks are public, so a model trained after publication may have seen them. The tasks and the catalog were written by the same person, which favours the catalog arm. Publish the answer files with the numbers, including bad results.
