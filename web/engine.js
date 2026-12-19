// Talks to knotwork.wasm. Works in the browser and in Node (see smoke.mjs).
// It sends the same JSON-RPC messages an MCP client would.

const META = {
  "io.modelcontextprotocol/protocolVersion": "2026-07-28",
  "io.modelcontextprotocol/clientCapabilities": {},
};

export async function load(source) {
  let bytes = source;
  if (typeof source === "string") {
    const res = await fetch(source);
    if (!res.ok) throw new Error(`could not download ${source} (${res.status})`);
    bytes = await res.arrayBuffer();
  }
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  let nextId = 1;

  function rpc(method, params = {}) {
    const msg = enc.encode(JSON.stringify({ jsonrpc: "2.0", id: nextId++, method, params: { ...params, _meta: META } }));
    const ptr = x.alloc(msg.length);
    new Uint8Array(x.memory.buffer, ptr, msg.length).set(msg); // read memory.buffer fresh: it can move
    const len = x.handle(ptr, msg.length);
    x.dealloc(ptr, msg.length);
    const text = dec.decode(new Uint8Array(x.memory.buffer, x.result_ptr(), len));
    return JSON.parse(text);
  }

  // Call a tool. Returns { ok, data } where data is the tool's structured result.
  function tool(name, args) {
    const r = rpc("tools/call", { name, arguments: args });
    if (r.error) return { ok: false, data: { error: r.error.message } };
    return { ok: !r.result.isError, data: r.result.structuredContent };
  }

  // Build the display mesh for a solid recipe. Returns { positions, indices } or { error }.
  function meshVia(fn, recipe) {
    const msg = enc.encode(JSON.stringify(recipe));
    const ptr = x.alloc(msg.length);
    new Uint8Array(x.memory.buffer, ptr, msg.length).set(msg);
    const len = x[fn](ptr, msg.length);
    x.dealloc(ptr, msg.length);
    return JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.result_ptr(), len)));
  }

  const solidMesh = (recipe) => meshVia("solid_mesh", recipe);
  const surfaceMesh = (data) => meshVia("surface_mesh", data);
  return { rpc, tool, solidMesh, surfaceMesh };
}

const isNum = (v) => typeof v === "number" && Number.isFinite(v);
const isPoint = (v) => Array.isArray(v) && v.length === 3 && v.every(isNum);
const isLine = (v) => v && typeof v === "object" && !Array.isArray(v) && isPoint(v.start) && isPoint(v.end);

// Pull every point and line out of a run_graph result, with the port each came from.
export function collect(outputs) {
  const points = [];
  const lines = [];
  const solids = [];
  const surfaces = [];
  for (const [node, ports] of Object.entries(outputs || {})) {
    for (const [port, branches] of Object.entries(ports)) {
      for (const items of Object.values(branches)) {
        for (const item of items) {
          if (isPoint(item)) points.push({ p: item, from: `${node}.${port}` });
          else if (item && typeof item === "object" && Array.isArray(item.samples)) {
            for (let i = 1; i < item.samples.length; i++) lines.push({ a: item.samples[i - 1], b: item.samples[i], from: `${node}.${port}`, curve: true });
          }
          else if (item && typeof item === "object" && item.data && item.surface) surfaces.push({ data: item.data, from: `${node}.${port}` });
          else if (item && typeof item === "object" && item.recipe) solids.push({ recipe: item.recipe, from: `${node}.${port}` });
          else if (isLine(item)) lines.push({ a: item.start, b: item.end, from: `${node}.${port}` });
        }
      }
    }
  }
  return { points, lines, solids, surfaces };
}

// Turns line segments into a cut file: segments that meet end to start are joined into one path
// (closed when the last point returns to the first), units are millimetres, and Y points up
// the way a drawing does. Only the X-Y plane is written.
export function toSvg(lines) {
  const same = (a, b) => Math.abs(a[0] - b[0]) < 1e-9 && Math.abs(a[1] - b[1]) < 1e-9;
  const paths = [];
  for (const { a, b } of lines) {
    const last = paths[paths.length - 1];
    if (last && same(last[last.length - 1], a)) last.push(b);
    else paths.push([a, b]);
  }
  const all = paths.flat();
  if (!all.length) return null;
  const xs = all.map((p) => p[0]), ys = all.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const f = (n) => String(Math.round(n * 1000) / 1000);
  const d = paths.map((p) => {
    const closed = p.length > 2 && same(p[0], p[p.length - 1]);
    const pts = closed ? p.slice(0, -1) : p;
    return "M" + pts.map((q) => `${f(q[0] - x0)} ${f(y1 - q[1])}`).join("L") + (closed ? "Z" : "");
  });
  const w = f(Math.max(x1 - x0, 0.1)), h = f(Math.max(y1 - y0, 0.1));   // a straight horizontal or vertical line still needs a visible size
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}mm" height="${h}mm" viewBox="0 0 ${w} ${h}">\n` +
    `<path fill="none" stroke="#ff0000" stroke-width="0.1" d="${d.join(" ")}"/>\n</svg>\n`;
}
