//! Components that change the shape of a tree: how items are grouped into branches.
//! A branch is one list; downstream components run once per branch.

use crate::{add_tree, num, spec, whole};
use knotwork_core::{Catalog, Path, PortSpec, Tree, Value, ValueType::Any, ValueType::Number};

fn child(path: &Path, i: usize) -> Path {
    let mut p = path.0.clone();
    p.push(i);
    Path(p)
}

pub fn register(c: &mut Catalog) {
    add_tree(
        c,
        spec(
            "graft",
            "Graft",
            "trees",
            "Puts every item into a branch of its own: a branch {0} holding 3 items becomes branches {0;0}, {0;1} and {0;2} with one item each. Use it when a later component should treat each item separately instead of as part of a list.",
            &[
                "one branch per item",
                "separate each item",
                "make branches",
                "tree from list",
                "split into branches",
                "each item alone",
            ],
            vec![PortSpec::new("values", Any, "The items to separate")],
            vec![PortSpec::new(
                "values",
                Any,
                "The same items, one branch each",
            )],
        ),
        |inputs| {
            let mut out = Tree::new();
            for (path, items) in inputs[0].branches() {
                for (i, item) in items.iter().enumerate() {
                    out.extend(&child(path, i), [item.clone()]);
                }
            }
            Ok(vec![out])
        },
    );

    add_tree(
        c,
        spec(
            "flatten",
            "Flatten",
            "trees",
            "Puts every item of every branch into one single branch {0}, keeping the order of the branches. The opposite of graft. Careful: it throws away the grouping, so a later step cannot tell which items belonged together.",
            &[
                "merge branches",
                "one list",
                "remove tree structure",
                "flat list",
                "collapse tree",
                "ungroup",
            ],
            vec![PortSpec::new("values", Any, "The tree to flatten")],
            vec![PortSpec::new("values", Any, "All items in one branch")],
        ),
        |inputs| {
            let mut out = Tree::new();
            let all: Vec<Value> = inputs[0].branches().values().flatten().cloned().collect();
            out.extend(&Path::root(), all);
            Ok(vec![out])
        },
    );

    add_tree(
        c,
        spec(
            "partition",
            "Partition",
            "trees",
            "Cuts each list into pieces of a set size, one branch per piece: 5 items with size 2 give branches of 2, 2 and 1 items. The last piece is shorter when the items do not divide evenly. Use it for pairs, triples or rows of a grid.",
            &[
                "chunk",
                "group items",
                "pairs",
                "split list into groups",
                "rows",
                "batch",
                "partition list",
            ],
            vec![
                PortSpec::new("values", Any, "The items to cut"),
                PortSpec::new("size", Number, "Items per piece (whole number, 1 or more)")
                    .with_default(Value::Number(2.0)),
            ],
            vec![PortSpec::new("values", Any, "The pieces, one branch each")],
        ),
        |inputs| {
            let size_items: Vec<&Value> = inputs[1].branches().values().flatten().collect();
            if size_items.len() != 1 {
                return Err(format!("size takes one number, got {}", size_items.len()).into());
            }
            let size = whole(num(size_items[0])?, "size")?;
            if size < 1 {
                return Err("size must be 1 or more".into());
            }
            let mut out = Tree::new();
            for (path, items) in inputs[0].branches() {
                for (i, piece) in items.chunks(size as usize).enumerate() {
                    out.extend(&child(path, i), piece.iter().cloned());
                }
            }
            Ok(vec![out])
        },
    );
    add_tree(
        c,
        spec(
            "flip",
            "Flip",
            "trees",
            "Swaps rows and columns. Each branch is a row; the result has one branch per column, holding the nth item of every row. Rows of 4 items in 3 branches become 4 branches of 3 items. If rows have different lengths, a short row simply has no item in the later columns. Use it to take columns of a grid that partition gave you as rows.",
            &[
                "flip matrix",
                "transpose",
                "swap rows and columns",
                "columns from rows",
                "rotate table",
                "invert tree",
            ],
            vec![PortSpec::new("values", Any, "The tree to flip")],
            vec![PortSpec::new("values", Any, "One branch per column")],
        ),
        |inputs| {
            let mut out = Tree::new();
            let mut longest = 0;
            for items in inputs[0].branches().values() {
                longest = longest.max(items.len());
            }
            for j in 0..longest {
                let column: Vec<Value> = inputs[0]
                    .branches()
                    .values()
                    .filter_map(|items| items.get(j).cloned())
                    .collect();
                out.extend(&child(&Path::root(), j), column);
            }
            Ok(vec![out])
        },
    );
    add_tree(
        c,
        spec(
            "clean_tree",
            "Clean Tree",
            "trees",
            "Removes the empty branches of a tree, so later components do not run on, or fail on, branches with no items. Branches that hold items are left exactly as they are. A filter that kept no items from some branch is the usual source of empty branches.",
            &[
                "remove empty branches",
                "prune tree",
                "delete empty",
                "tidy tree",
                "drop empty lists",
                "clean empty",
            ],
            vec![PortSpec::new("values", Any, "The tree to clean")],
            vec![PortSpec::new(
                "values",
                Any,
                "The tree without empty branches",
            )],
        ),
        |inputs| {
            let mut out = Tree::new();
            for (path, items) in inputs[0].branches() {
                if !items.is_empty() {
                    out.extend(path, items.iter().cloned());
                }
            }
            Ok(vec![out])
        },
    );

    add_tree(
        c,
        spec(
            "tree_branch",
            "Tree Branch",
            "trees",
            "Picks one branch out of a tree by its position (0 is the first branch, in path order) and returns it as a branch of its own. Use it to take one row of a grid that partition made, or one column after flip. The error names how many branches there are.",
            &[
                "pick branch",
                "get branch",
                "one row",
                "one column",
                "extract branch",
                "select branch",
                "split tree",
            ],
            vec![
                PortSpec::new("values", Any, "The tree to pick from"),
                PortSpec::new("index", Number, "Which branch: 0 is the first")
                    .with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("values", Any, "The chosen branch")],
        ),
        |inputs| {
            let idx_items: Vec<&Value> = inputs[1].branches().values().flatten().collect();
            if idx_items.len() != 1 {
                return Err(format!("index takes one number, got {}", idx_items.len()).into());
            }
            let idx = whole(num(idx_items[0])?, "index")?;
            let n = inputs[0].branch_count();
            if idx < 0 || idx as usize >= n {
                return Err(format!(
                    "index {idx} is out of range: the tree has {n} branch{}",
                    if n == 1 { "" } else { "es" }
                )
                .into());
            }
            let (_, items) = inputs[0]
                .branches()
                .iter()
                .nth(idx as usize)
                .expect("index checked");
            let mut out = Tree::new();
            out.extend(&Path::root(), items.iter().cloned());
            Ok(vec![out])
        },
    );
}
