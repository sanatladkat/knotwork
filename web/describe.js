// "Describe it" without any account or key: build a prompt that any AI assistant can answer
// with a graph, then check the answer with the same validator an agent would use.

const first = (s) => s.split(/(?<=\.)\s/)[0];

const port = (p) => {
  const def = p.default === null || p.default === undefined ? "" : `=${JSON.stringify(p.default)}`;
  return `${p.name}:${p.type}${p.access === "list" ? "[]" : ""}${def}`;
};

// One short line per component: what it takes, what it gives, what it is for.
export function catalogLines(k) {
  const ids = k.tool("list_components", {}).data.components.map((c) => c.id);
  return ids.map((id) => {
    const d = k.tool("describe_component", { id }).data;
    return `${id}(${d.inputs.map(port).join(", ")}) -> ${d.outputs.map(port).join(", ")}  ${first(d.description)}`;
  });
}

const FORMAT = `A graph is JSON: {"nodes":[{"id":"a","component":"<component id>","inputs":{"<port>":<literal>}}],"wires":[{"from":"<node>.<output port>","to":"<node>.<input port>"}]}.
Rules:
- Use only the components listed below, with exactly their port names. Never invent a component or port.
- An input gets its value from a wire OR a literal in "inputs", never both. A port with a default may be left out.
- A number the user may want to change must be its own "number" node ({"component":"number","inputs":{"value":5}}), wired onward.
- Lists in a literal are plain JSON arrays. Lists wired together are matched item by item; the shorter list repeats its last item.
- Points are [x,y,z]. Vectors are {"vector":[x,y,z]}. A line is {"start":[x,y,z],"end":[x,y,z]}.
- Port types: number, bool, text, point, vector, line, solid, curve, surface, any. "[]" after a type marks a port that takes the whole list. Types must match across a wire.
- A solid, curve or surface can never be written as a literal. Only a component can make one, so wire it in.
- To draw a closed outline from points, join each point to the next with "line" (start = the points, end = the same points passed through "shift" with offset 1).
- Reply with the graph JSON only.`;

export function buildPrompt(k, request) {
  return `Build a graph for the Knotwork node engine that does this:\n\n${request.trim()}\n\n${FORMAT}\n\nComponents (id(inputs) -> outputs  purpose):\n${catalogLines(k).join("\n")}\n`;
}

// Pulls the first JSON object out of a reply that may have prose or a code fence around it.
export function extractGraph(text) {
  const start = text.indexOf("{");
  if (start < 0) throw new Error("There is no JSON in that text.");
  let depth = 0, inStr = false, esc = false;
  for (let i = start; i < text.length; i++) {
    const c = text[i];
    if (inStr) { if (esc) esc = false; else if (c === "\\") esc = true; else if (c === '"') inStr = false; continue; }
    if (c === '"') inStr = true;
    else if (c === "{") depth++;
    else if (c === "}" && --depth === 0) return JSON.parse(text.slice(start, i + 1));
  }
  throw new Error("The JSON in that text is cut off.");
}

export function fixRequest(error) {
  return `The graph did not run. The engine says:\n\n${error}\n\nFix it and reply with the full corrected graph JSON only.`;
}
