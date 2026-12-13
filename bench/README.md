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

## Results: run 1 (basic tasks)

One run, 16 tasks, one agent per task and arm, the same mid-size model in both arms, run on 2026-12-13. Answer files are in `bench/results/`.

| | free text | catalog |
|---|---|---|
| correct | 5 | 16 |
| hallucinated component | 6 | 0 |
| invalid (wrong port names) | 5 | 0 |
| wrong value | 0 | 0 |

Free text failed mostly by inventing names that look reasonable (`mean`, `max`, `abs`, `divide_curve`, `reverse_list`) or by guessing port names (`list`, `else`, `end`). It never produced a wrong answer from a graph that ran.

What this does and does not show:
- The tasks are basic: one to three components each. They show that an agent cannot guess this catalog's names, which is expected for any new library. They say nothing about harder, real design work.
- The catalog arm used the command line (`components search`, `describe`, `run`), not the MCP server. Both expose the same catalog, but the server itself was not part of this run.
- The catalog arm could run its graph and see the value before answering, which the free-text arm could not. Part of the gap is that self-check, not only the catalog. A fairer control would give the free-text arm a runner too.
- Tasks, catalog and graph format were written by the same person. One run, no repeats.
