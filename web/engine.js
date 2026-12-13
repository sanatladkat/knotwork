// Talks to knotwork.wasm. Works in the browser and in Node (see smoke.mjs).
// It sends the same JSON-RPC messages an MCP client would.

const META = {
  "io.modelcontextprotocol/protocolVersion": "2026-07-28",
  "io.modelcontextprotocol/clientCapabilities": {},
};

export async function load(source) {
  const bytes = typeof source === "string" ? await (await fetch(source)).arrayBuffer() : source;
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

  return { rpc, tool };
}

const isNum = (v) => typeof v === "number" && Number.isFinite(v);
const isPoint = (v) => Array.isArray(v) && v.length === 3 && v.every(isNum);
const isLine = (v) => v && typeof v === "object" && !Array.isArray(v) && isPoint(v.start) && isPoint(v.end);

// Pull every point and line out of a run_graph result, with the port each came from.
export function collect(outputs) {
  const points = [];
  const lines = [];
  for (const [node, ports] of Object.entries(outputs || {})) {
    for (const [port, branches] of Object.entries(ports)) {
      for (const items of Object.values(branches)) {
        for (const item of items) {
          if (isPoint(item)) points.push({ p: item, from: `${node}.${port}` });
          else if (isLine(item)) lines.push({ a: item.start, b: item.end, from: `${node}.${port}` });
        }
      }
    }
  }
  return { points, lines };
}
