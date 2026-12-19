# Architecture

## Pieces

- **Value / ValueType** (`value.rs`): number, bool, text, point, vector, line, solid, curve, surface. A wire can only join ports of the same type. There is no implicit conversion yet. A port may also be generic (`any`), see below. Solids, curves and surfaces cannot be written as literals; only a component can make one (see Geometry values).
- **Tree / Path** (`tree.rs`): values grouped into branches addressed by a path such as `{0;2}`. A single value is a tree with one branch holding one item.
- **Component / ComponentSpec** (`component.rs`): a component describes itself (id, name, category, description, keywords, typed ports with defaults and an access mode) and runs in one of three modes. *Item* components compute one set of matched input items at a time. *Branch* components (those with a list input) receive a whole list. *Tree* components (`restructures`: graft, flatten, partition, flip, tree branch, clean tree) receive whole trees and change how items are grouped. The engine handles trees and list matching, so components stay simple.
- **Catalog** (`catalog.rs`): the only components that exist, with task search.
- **GraphFile** (`graph.rs`): the JSON format. Nodes may give literal values for unwired inputs. Wires are `node.port -> node.port`.
- **evaluate / apply** (`eval.rs`): validation, ordering and execution.

## Validation, in order

1. Node ids are unique and every component exists in the catalog.
2. Every wire names real nodes and ports, joins matching types, and each input has at most one wire.
3. A literal may not be given for an input that is also wired, and must parse as the input's type.
4. The graph has no cycles.
5. At run time, every unwired input needs a literal or a default.
6. After each component runs, its outputs are checked against the declared types.

## List matching

For one component:

1. If every input has a single branch, that branch is used and the component runs once per matched item.
2. If some inputs have several branches, the component runs once per branch path in the union of those paths. Single-branch inputs are reused for every path. A multi-branch input with no branch at a needed path is an error.
3. Within a branch, the lists are matched by the longest one. Shorter lists repeat their last item.
4. If any input list is empty, the result for that branch is empty and the component does not run.

### Branch components

A component with a list input (for example `sum` or `shift`) runs once per branch path instead of once per item. List inputs receive the whole branch. Every other input must hold exactly one item in that branch; more than one is an error, and none gives an empty result. Outputs go to the same branch path. `knotwork components describe <id>` states which rule applies.

This is a simplified version of the "longest list" matching common in visual programming tools. It is deliberately strict so that surprises become errors.

## Generic ports

A port of type `any` accepts one concrete type, and **all `any` ports of one component share the same type** in a given graph. The type is worked out per node, in run order: from what is wired into it, from the type of a literal, or from a default. `reverse` of points gives points; `merge` of numbers and text is an error that names the port.

- A wire into a fixed-type port from a generic output is checked against the resolved type, so a list of numbers cannot be wired into `distance`.
- If nothing fixes the type, the error names the missing input.
- At run time the engine also checks that every value on generic inputs has one type, and that generic outputs have that type.

## Literals

A JSON array is a list of items. On a fixed `point` port, an array of three numbers is a single point and an array of arrays is a list of points. On a generic port an array is always a list, so `[1, 2, 3]` is three numbers and a single point is written `[[1, 2, 3]]`. An empty list has no type and is rejected on a generic port.

## Geometry values

- **Solid** is a recipe, not a body: a box, cylinder or sphere, a move, a boolean of two solids, an extruded outline or a revolved outline. `knotwork-core` holds the recipe and has no kernel dependency. `knotwork-components` builds the real body with the `brepkit` crates when something measures or draws it. Each boolean is built once when it is made, so a recipe the kernel cannot do is refused where it was made, and the error names that component.
- **Curve** is a NURBS curve (degree, knots, control points, weights) with points sampled along it for drawing. Arcs are exact rational curves.
- **Surface** is a NURBS surface, made by lofting curves. It carries a grid of control points.
- **Outlines**: extrude and revolve take a list of points, not a curve. `curve_outline` turns a curve into such a list, so a circle becomes a polygon with as many sides as you ask for.
- Hosts that draw geometry ask the engine for a mesh (`solid_mesh`, `surface_mesh` in the WebAssembly build).

## The browser build

`web/index.html` is the landing page; `web/app.html` is the demo. The demo loads `knotwork.wasm` through `engine.js`, runs the same tools an agent uses, and draws on a canvas: lines and points directly, solids and surfaces with WebGL, which sorts by depth for every pixel (browsers without WebGL fall back to depth-sorted triangles on the 2D canvas). A share link holds the whole graph and the list of drawn nodes in the address (`#g=...&show=...`). Adding `&embed=1` hides everything except the sliders and the picture, for use in an iframe.

## Known limits

- Only one type variable per component: two generic ports cannot have different types.
- `sum`, `average` and `sort` work on numbers only.
- Extruded and revolved shapes are polygons, so a round part has one flat facet per outline point.
- No fillets, shells or meshes; no curve joining or curve/curve intersection; surfaces come only from lofting; export is a flat SVG.
- No type uses `text` in a port yet.
- There is no wire canvas in the demo: connections are made with dropdowns.
