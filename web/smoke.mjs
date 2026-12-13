// Run with: node web/smoke.mjs   (after building the wasm file into web/)
import { readFileSync } from "node:fs";
import { load, collect } from "./engine.js";
import { EXAMPLES } from "./examples.js";

const k = await load(readFileSync(new URL("./knotwork.wasm", import.meta.url)));
let failed = 0;
const check = (name, cond) => { console.log(cond ? "ok  " : "FAIL", name); if (!cond) failed++; };

const found = k.tool("search_components", { query: "divide evenly", limit: 3 });
check("search finds range first", found.ok && found.data.results[0].id === "range");

for (const [name, graph] of Object.entries(EXAMPLES)) {
  const r = k.tool("run_graph", { graph, show: "all" });
  check(`example '${name}' runs`, r.ok);
  const g = collect(r.data.outputs);
  check(`example '${name}' makes geometry`, g.points.length > 0 && g.lines.length > 0);
}

const fan = k.tool("run_graph", { graph: EXAMPLES.fan, show: "all" });
const slid = structuredClone(EXAMPLES.fan);
slid.nodes.find((n) => n.id === "divisions").inputs.value = 10;
const fan10 = k.tool("run_graph", { graph: slid, show: "all" });
check("a slider change changes the result", collect(fan10.data.outputs).lines.length === 12 && collect(fan.data.outputs).lines.length === 8);  // 12 and 8 lines: the ribs plus the base line

const bad = k.tool("run_graph", { graph: { nodes: [{ id: "a", component: "distnce" }], wires: [] } });
check("a made-up component is refused with a suggestion", !bad.ok && bad.data.error.includes("distance"));

process.exit(failed ? 1 : 0);
