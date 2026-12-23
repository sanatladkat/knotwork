// Run with: node web/smoke.mjs   (after building the wasm file into web/)
import { readFileSync } from "node:fs";
import { load, collect, toSvg } from "./engine.js";
import { EXAMPLES, PAGE, READ, TEMPLATES } from "./examples.js";
import { existsSync } from "node:fs";

const k = await load(readFileSync(new URL("./knotwork.wasm", import.meta.url)));
let failed = 0;
const check = (name, cond) => { console.log(cond ? "ok  " : "FAIL", name); if (!cond) failed++; };

const found = k.tool("search_components", { query: "divide evenly", limit: 3 });
check("search finds range first", found.ok && found.data.results[0].id === "range");

for (const [name, graph] of Object.entries(EXAMPLES)) {
  const r = k.tool("run_graph", { graph, show: "all" });
  check(`example '${name}' runs`, r.ok);
  const g = collect(r.data.outputs);
  check(`example '${name}' makes geometry`, (g.points.length > 0 && g.lines.length > 0) || g.solids.length > 0);
}

const fan = k.tool("run_graph", { graph: EXAMPLES.fan, show: "all" });
const slid = structuredClone(EXAMPLES.fan);
slid.nodes.find((n) => n.id === "divisions").inputs.value = 10;
const fan10 = k.tool("run_graph", { graph: slid, show: "all" });
check("a slider change changes the result", collect(fan10.data.outputs).lines.length === 12 && collect(fan.data.outputs).lines.length === 8);  // 12 and 8 lines: the ribs plus the base line

const bad = k.tool("run_graph", { graph: { nodes: [{ id: "a", component: "distnce" }], wires: [] } });
check("a made-up component is refused with a suggestion", !bad.ok && bad.data.error.includes("distance"));

const lines = (name, change) => {
  const g = structuredClone(EXAMPLES[name]);
  for (const [id, v] of Object.entries(change || {})) g.nodes.find((n) => n.id === id).inputs.value = v;
  const r = k.tool("run_graph", { graph: g, show: "all" });
  return r.ok ? collect(r.data.outputs).lines.length : -1;
};
check("facade: 14 x 7 panels give 98 ribs", lines("attractor_facade") === 98);
check("facade: 5 x 4 panels give 20 ribs", lines("attractor_facade", { columns: 5, rows: 4 }) === 20);
check("stair: 20 steps give 20 treads", lines("spiral_stair") === 20);
check("stair: 7 steps give 7 treads", lines("spiral_stair", { steps: 7 }) === 7);

// laser-cut plate: three closed outlines (plate, two holes), 80 x 30 mm
{
  const r = k.tool("run_graph", { graph: EXAMPLES.sign_plate, show: "all" });
  check("sign plate runs", r.ok);
  const sink = (ids) => Object.fromEntries(Object.entries(r.data.outputs).filter(([id]) => ids.includes(id)));
  const cut = collect(sink(["plate_edge", "hole_a_edge", "hole_b_edge"]));
  const svg = toSvg(cut.lines);
  check("svg has three closed paths", (svg.match(/Z/g) || []).length === 3);
  check("svg is 80 x 30 mm", svg.includes('width="80mm"') && svg.includes('height="30mm"'));
}

// flat-pack box: six closed outlines that do not overlap on the sheet; kerf widens each cut
{
  const ids = ["base", "front", "back", "side_a", "side_b", "lid"];
  const sheet = (kerf) => {
    const g = structuredClone(EXAMPLES.flat_pack_box);
    g.nodes.find((n) => n.id === "kerf").inputs.value = kerf;
    const r = k.tool("run_graph", { graph: g, show: "all" });
    const boxes = ids.map((id) => {
      const pts = collect({ [`${id}_cut`]: r.data.outputs[`${id}_cut`] }).points.map((q) => q.p);
      return { x0: Math.min(...pts.map((q) => q[0])), x1: Math.max(...pts.map((q) => q[0])), y0: Math.min(...pts.map((q) => q[1])), y1: Math.max(...pts.map((q) => q[1])) };
    });
    return { r, boxes };
  };
  const { r, boxes } = sheet(0);
  check("flat pack box runs", r.ok);
  const overlap = (a, b) => a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1;
  let clash = 0;
  for (let i = 0; i < boxes.length; i++) for (let j = i + 1; j < boxes.length; j++) if (overlap(boxes[i], boxes[j])) clash++;
  check("box panels do not overlap on the sheet", clash === 0);
  const svg = toSvg(collect(Object.fromEntries(ids.map((id) => [`${id}_edge`, r.data.outputs[`${id}_edge`]]))).lines);
  check("box svg has six closed paths", (svg.match(/Z/g) || []).length === 6);
  check("base is 60 x 40 plus fingers (66 x 46)", boxes[0].x1 - boxes[0].x0 === 66 && boxes[0].y1 - boxes[0].y0 === 46);
  check("lid is a plain 60 x 40 rectangle", boxes[5].x1 - boxes[5].x0 === 60 && boxes[5].y1 - boxes[5].y0 === 40);
  const k2 = sheet(0.2).boxes;
  const near = (a, b) => Math.abs(a - b) < 1e-6;
  check("kerf 0.2 grows every cut by 0.1 on each side", near(k2[0].x1 - k2[0].x0, 66.2) && near(k2[5].y1 - k2[5].y0, 40.2));
}

// the attractor really changes heights: the panel nearest it is the tallest
const ribs = (ax) => {
  const g = structuredClone(EXAMPLES.attractor_facade);
  g.nodes.find((n) => n.id === "attractor_x").inputs.value = ax;
  const r = k.tool("run_graph", { graph: g, show: "all" });
  return collect(r.data.outputs).lines.map((l) => l.b[2] - l.a[2]);
};
const near = ribs(0), far = ribs(13);
check("moving the attractor moves the tall ribs", near[0] > near[13] && far[13] > far[0]);


// the rationalised facade: heights land on the module, and a coarser module needs fewer different lengths
{
  const heights = (tenths) => {
    const g = structuredClone(EXAMPLES.facade_panels);
    g.nodes.find((n) => n.id === "module_tenths").inputs.value = tenths;
    const r = k.tool("run_graph", { graph: g, show: "all" });
    return r.ok ? collect(r.data.outputs).lines.map((l) => l.b[2] - l.a[2]) : null;
  };
  const distinct = (h) => new Set(h.map((x) => Math.round(x * 1e4))).size;
  const fine = heights(2), coarse = heights(10);
  check("rationalised facade: 98 ribs", fine && fine.length === 98 && coarse.length === 98);
  check("rationalised facade: every rib height is a multiple of the module", coarse.every((h) => Math.abs(h / 1 - Math.round(h / 1)) < 1e-6) && fine.every((h) => Math.abs(h / 0.2 - Math.round(h / 0.2)) < 1e-6));
  check("rationalised facade: a coarser module needs fewer different lengths", distinct(coarse) < distinct(fine));
}

// trees: partition makes branches, and a later component runs once per branch
{
  const g = { nodes: [{ id: "p", component: "partition", inputs: { values: [1, 2, 3, 4, 5], size: 2 } }, { id: "s", component: "sum" }], wires: [{ from: "p.values", to: "s.values" }] };
  const r = k.tool("run_graph", { graph: g, show: "all" });
  check("partition makes three branches", r.ok && Object.keys(r.data.outputs.p.values).length === 3);
  check("sum runs once per branch (3, 7, 5)", r.ok && JSON.stringify(Object.values(r.data.outputs.s.total).flat()) === "[3,7,5]");
}

// solids: the bracket example. Its volume has a closed form for ANY slider values, because the plate is sized
// round the post and the hole so they never overlap. If they did overlap the union volume would come out smaller.
{
  const bracketVolume = (v) => {
    const g = structuredClone(EXAMPLES.bracket);
    for (const [id, val] of Object.entries(v)) g.nodes.find((n) => n.id === id).inputs.value = val;
    const r = k.tool("run_graph", { graph: g, show: "all" });
    return { r, vol: r.ok ? Object.values(r.data.outputs.size.volume)[0][0] : NaN };
  };
  const expected = (v) => {
    const x = 2 * v.post_radius + 2 * v.hole_radius + v.extra_length + 18, y = 2 * (v.post_radius + v.hole_radius) + v.extra_depth;
    return x * y * v.thickness - Math.PI * v.hole_radius ** 2 * v.thickness + Math.PI * v.post_radius ** 2 * v.post_height;
  };
  const base = { extra_length: 30, extra_depth: 10, thickness: 6, hole_radius: 7, post_radius: 5, post_height: 25 };
  const cases = [base, { ...base, extra_length: 0, extra_depth: 0 }, { ...base, hole_radius: 21, post_radius: 15, extra_length: 0, extra_depth: 0 },
    { ...base, hole_radius: 1, post_radius: 15, extra_length: 0 }, { ...base, hole_radius: 21, post_radius: 1, extra_depth: 0 }, { ...base, thickness: 18, post_height: 75 }];
  const r = bracketVolume(base).r;
  check("bracket runs", r.ok);
  for (const c of cases) {
    const { vol } = bracketVolume(c), want = expected(c);
    check(`bracket volume ${vol.toFixed(1)} matches ${want.toFixed(1)} for ${JSON.stringify(c).slice(1, 70)}`, Math.abs(vol - want) / want < 0.003);
  }
  if (r.ok) {
    const g = collect({ bracket: r.data.outputs.bracket });
    check("a solid is collected for drawing", g.solids.length === 1);
    const m = k.solidMesh(g.solids[0].recipe);
    check("the solid has a display mesh", m.positions && m.indices.length > 100 && m.indices.length % 3 === 0);
    check("a bad recipe gives an error, not a crash", k.solidMesh({ op: "nope" }).error !== undefined);
  }
}

// curves: the curved ribs example
{
  const r = k.tool("run_graph", { graph: EXAMPLES.curved_ribs, show: "all" });
  check("curved ribs runs", r.ok);
  if (r.ok) {
    const g = collect({ edge: r.data.outputs.edge, rib: r.data.outputs.rib });
    check("curves are drawn as lines and the ribs are lines", g.lines.filter((l) => l.curve).length === 96 && g.lines.filter((l) => !l.curve).length === 15);
  }
}

// solids: the turned vase, volume from the frustum formula worked out by hand
{
  const r = k.tool("run_graph", { graph: EXAMPLES.turned_vase, show: "all" });
  check("turned vase runs", r.ok);
  if (r.ok) {
    const vol = Object.values(r.data.outputs.size.volume)[0][0];
    const seg = (x1, z1, x2, z2) => ((z2 - z1) * (x1 * x1 + x1 * x2 + x2 * x2)) / 3;
    const xs = EXAMPLES.turned_vase.nodes.find((n) => n.id === "profile_x").inputs.a.map((v) => v * 8);
    const zs = EXAMPLES.turned_vase.nodes.find((n) => n.id === "profile_z").inputs.a.map((v) => v * 30);
    let want = 0;
    for (let i = 0; i < xs.length; i++) want += seg(xs[i], zs[i], xs[(i + 1) % xs.length], zs[(i + 1) % xs.length]);
    want *= Math.PI;
    check(`vase volume ${vol.toFixed(2)} matches ${want.toFixed(2)}`, Math.abs(vol - want) / want < 0.005);
    const g = collect({ vase: r.data.outputs.vase });
    check("the vase is collected and has a mesh", g.solids.length === 1 && k.solidMesh(g.solids[0].recipe).indices.length > 100);
  }
}

// surfaces: the lofted tower
{
  const r = k.tool("run_graph", { graph: EXAMPLES.lofted_tower, show: "all" });
  check("lofted tower runs", r.ok);
  if (r.ok) {
    const g = collect({ skin: r.data.outputs.skin });
    check("a surface is collected", g.surfaces.length === 1);
    const m = k.surfaceMesh(g.surfaces[0].data);
    check("the surface has a display mesh", m.positions && m.indices.length === 40 * 40 * 6);
    check("cladding area is a plausible number", Object.values(r.data.outputs.cladding.area)[0][0] > 1000);
  }
}

// solids: the washer, a curve turned into an outline, extruded, with a hole cut
{
  const r = k.tool("run_graph", { graph: EXAMPLES.washer, show: "all" });
  check("washer runs", r.ok);
  if (r.ok) {
    const vol = Object.values(r.data.outputs.size.volume)[0][0];
    const n = 48, R = 12, h = 4, t = 3;
    const want = ((n / 2) * R * R * Math.sin((2 * Math.PI) / n) - Math.PI * h * h) * t;
    check(`washer volume ${vol.toFixed(2)} matches ${want.toFixed(2)}`, Math.abs(vol - want) / want < 0.005);
  }
}

// solids: the donut, a circle drawn in the XZ plane and spun round the Z axis (Pappus: 2 pi R times the polygon area)
{
  const r = k.tool("run_graph", { graph: EXAMPLES.donut, show: "all" });
  check("donut runs", r.ok);
  if (r.ok) {
    const vol = Object.values(r.data.outputs.size.volume)[0][0];
    const n = 64, R = 12, m = 4, turn = 270 / 360;
    const want = 2 * Math.PI * R * ((n / 2) * m * m * Math.sin((2 * Math.PI) / n)) * turn;
    check(`donut volume ${vol.toFixed(2)} matches ${want.toFixed(2)}`, Math.abs(vol - want) / want < 0.005);
  }
}

// the coil: a spiral with beads spaced evenly along it
{
  const r = k.tool("run_graph", { graph: EXAMPLES.coil, show: "all" });
  check("coil runs", r.ok);
  if (r.ok) {
    const g = collect({ spiral: r.data.outputs.spiral, dots: r.data.outputs.dots });
    check("coil draws a curve and 61 beads", g.lines.some((l) => l.curve) && g.points.length === 61);
  }
}

// trees: a grid cut into rows, then flipped into columns
{
  const r = k.tool("run_graph", { graph: EXAMPLES.grid_net, show: "all" });
  check("grid net runs", r.ok);
  if (r.ok) {
    const rows = Object.keys(r.data.outputs.row_curves.curve).length;
    const cols = Object.keys(r.data.outputs.column_curves.curve).length;
    check(`6 across by 4 up gives ${rows} row curves and ${cols} column curves`, rows === 4 && cols === 6);
  }
}

// trees: branch structures that do not line up give an error that says what to do
{
  const part = (id, count) => [{ id: id + "s", component: "series", inputs: { count } }, { id, component: "partition", inputs: { size: 2 } }];
  const graph = {
    nodes: [...part("a", 6), ...part("b", 4), { id: "sum", component: "add" }],
    wires: [{ from: "as.series", to: "a.values" }, { from: "bs.series", to: "b.values" }, { from: "a.values", to: "sum.a" }, { from: "b.values", to: "sum.b" }],
  };
  const r = k.tool("run_graph", { graph, show: "all" });
  const msg = JSON.stringify(r.error ?? r.data ?? "");
  check("mismatched branch structures name the shapes and the fix", !r.ok && msg.includes("it has 2 branches") && msg.includes("flatten, graft or partition"));
}

// the landing page: every file it points at exists, and the app moved to app.html
{
  const { existsSync, readFileSync: read } = await import("node:fs");
  const html = read(new URL("./index.html", import.meta.url), "utf8");
  const refs = [...html.matchAll(/(?:src|poster|data-src|href)="(?!https?:|#|\.\/")([^"]+\.(?:mp4|jpg|png|html|js))"/g)].map((m) => m[1]);
  const gone = refs.filter((r) => !existsSync(new URL("./" + r, import.meta.url)));
  check(`the landing page's ${refs.length} local files all exist`, refs.length > 8 && gone.length === 0);
  if (gone.length) console.log("  missing:", gone);
  const app = read(new URL("./app.html", import.meta.url), "utf8");
  check("the app page is app.html and links back", app.includes('href="./"') && app.includes("describe.js"));
}

// the describe-it helpers
{
  const { buildPrompt, extractGraph } = await import("./describe.js");
  const p = buildPrompt(k, "a ring of 12 points");
  check("prompt lists every component with its ports", p.includes("circle_points(radius:number=1") && p.split("\n").filter((l) => /^[a-z0-9_]+\(.*\) -> /.test(l)).length === 110);
  check("prompt stays small enough to paste (under 24k characters)", p.length < 24000);
  const g = extractGraph('Here you go:\n```json\n{"nodes":[{"id":"a","component":"number","inputs":{"value":"}"}}],"wires":[]}\n```\nEnjoy');
  check("a graph is found inside prose and a code fence", g.nodes[0].id === "a");
}

// client pages and result cards only name things that exist
for (const [name, pg] of Object.entries(PAGE)) {
  const ids = new Set(EXAMPLES[name].nodes.map((n) => n.id)), nums = new Set(EXAMPLES[name].nodes.filter((n) => n.component === "number").map((n) => n.id));
  check(`client page for ${name}: every named slider is a number node`, Object.keys(pg.sliders || {}).every((i) => nums.has(i)));
  check(`client page for ${name}: every named result is a node`, Object.keys(pg.results || {}).every((i) => ids.has(i.split(":")[0])));
}
for (const [name, list] of Object.entries(READ)) check(`result cards for ${name} are nodes`, list.every((i) => EXAMPLES[name].nodes.some((n) => n.id === i.split(":")[0])));
for (const t of TEMPLATES) {
  check(`start screen: ${t.id} is an example with a client page`, !!EXAMPLES[t.id] && !!PAGE[t.id]);
  check(`start screen: picture for ${t.id} exists`, existsSync(new URL("./" + t.img, import.meta.url)));
  const nums = new Set(EXAMPLES[t.id].nodes.filter((n) => n.component === "number").map((n) => n.id));
  check(`start screen: every number in ${t.id} has a plain name`, [...nums].every((i) => PAGE[t.id].sliders?.[i]?.label));
}
// every template opens with something to look at: the nodes it shows must make geometry
import { SHOWN } from "./examples.js";
for (const t of TEMPLATES) {
  const r = k.tool("run_graph", { graph: EXAMPLES[t.id], show: "all" });
  const shown = SHOWN[t.id], kept = shown ? Object.fromEntries(Object.entries(r.data.outputs).filter(([id]) => shown.includes(id))) : r.data.outputs;
  const g = collect(kept);
  check(`start screen: ${t.id} shows something`, !shown || g.lines.length + g.solids.length + g.points.length > 0);
}
console.log(failed ? `${failed} FAILED` : "all passed");
process.exit(failed ? 1 : 0);
