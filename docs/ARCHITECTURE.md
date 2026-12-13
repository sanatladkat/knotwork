# Architecture

## Pieces

- **Value / ValueType** (`value.rs`): number, bool, text, point, line. A wire can only join ports of the same type. There is no implicit conversion yet.
- **Tree / Path** (`tree.rs`): values grouped into branches addressed by a path such as `{0;2}`. A single value is a tree with one branch holding one item.
- **Component / ComponentSpec** (`component.rs`): a component describes itself (id, name, category, description, keywords, typed ports with defaults) and computes one set of matched input items at a time. The engine handles trees and list matching, so components stay simple.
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

This is a simplified version of how Grasshopper matches lists. It is deliberately strict so that surprises become errors.

## Literals

A JSON array is a list of items. An array of three numbers for a `point` input is a single point. An array of arrays is a list of points.

## Known limits

- All component inputs are item access; there are no components that take a whole list yet.
- No geometry beyond points and lines.
- Components with no inputs are not supported.
