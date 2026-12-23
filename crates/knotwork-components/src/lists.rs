//! Components that take a whole list (branch mode). The ones that only move or pick
//! items are generic: they work on lists of any one type. Arithmetic ones need numbers.

use crate::{add, add_branch, boolean, num, numbers, spec, whole};
use knotwork_core::{
    Catalog, PortSpec, Value,
    ValueType::{Any, Bool, Number},
};

fn same(a: &Value, b: &Value, tol: f64) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x - y).abs() <= tol,
        (Value::Point(p), Value::Point(q)) | (Value::Vector(p), Value::Vector(q)) => {
            p.distance_to(q) <= tol
        }
        _ => a == b,
    }
}

fn numbers_in() -> PortSpec {
    PortSpec::new("values", Number, "The list of numbers").as_list()
}

fn any_in() -> PortSpec {
    PortSpec::new("values", Any, "The list").as_list()
}

pub fn register(c: &mut Catalog) {
    add_branch(
        c,
        spec(
            "sum",
            "Sum",
            "lists",
            "Adds up every number in a list. An empty list gives 0.",
            &["total", "add all", "accumulate", "add up"],
            vec![numbers_in()],
            vec![PortSpec::new("total", Number, "The sum")],
        ),
        |args| Ok(vec![vec![Value::Number(numbers(args[0])?.iter().sum())]]),
    );

    add_branch(
        c,
        spec(
            "average",
            "Average",
            "lists",
            "The mean of the numbers in a list. Fails on an empty list.",
            &["mean", "midpoint of values", "typical value"],
            vec![numbers_in()],
            vec![PortSpec::new("average", Number, "The mean")],
        ),
        |args| {
            let n = numbers(args[0])?;
            if n.is_empty() {
                return Err("cannot average an empty list".into());
            }
            Ok(vec![vec![Value::Number(
                n.iter().sum::<f64>() / n.len() as f64,
            )]])
        },
    );

    add_branch(
        c,
        spec(
            "sort",
            "Sort List",
            "lists",
            "Sorts a list of numbers from smallest to largest.",
            &["order", "ascending", "rank", "arrange"],
            vec![numbers_in()],
            vec![PortSpec::new("values", Number, "The sorted list")],
        ),
        |args| {
            let mut n = numbers(args[0])?;
            n.sort_by(|a, b| a.total_cmp(b));
            Ok(vec![n.into_iter().map(Value::Number).collect()])
        },
    );

    add_branch(
        c,
        spec(
            "sort_by_key",
            "Sort By Key",
            "lists",
            "Puts the items of a list in order of a second list of numbers (the keys), smallest key first. Use it to sort anything, not just numbers: curves by length, points by distance. Needs exactly one key per item; equal keys keep their original order.",
            &[
                "order by",
                "rank by",
                "sort curves by length",
                "sort points by distance",
                "sort with keys",
                "arrange by value",
                "sort items",
            ],
            vec![
                PortSpec::new("values", Any, "The items to put in order").as_list(),
                PortSpec::new("keys", Number, "One number per item, to sort by").as_list(),
            ],
            vec![
                PortSpec::new("values", Any, "The items, in order"),
                PortSpec::new("keys", Number, "The keys, in the same order"),
            ],
        ),
        |args| {
            let keys = numbers(args[1])?;
            if keys.len() != args[0].len() {
                return Err(format!(
                    "there must be one key per item: {} items but {} keys",
                    args[0].len(),
                    keys.len()
                )
                .into());
            }
            let mut order: Vec<usize> = (0..keys.len()).collect();
            order.sort_by(|&a, &b| keys[a].total_cmp(&keys[b]));
            Ok(vec![
                order.iter().map(|&i| args[0][i].clone()).collect(),
                order.iter().map(|&i| Value::Number(keys[i])).collect(),
            ])
        },
    );

    add_branch(
        c,
        spec(
            "dedupe",
            "Remove Duplicates",
            "lists",
            "Removes repeated items from a list, keeping the first of each and the original order. Numbers, points and vectors count as the same when they are within the tolerance of each other; anything else must match exactly. The second output says how many were removed.",
            &[
                "unique",
                "remove duplicate points",
                "remove repeated",
                "distinct",
                "cull duplicates",
                "no repeats",
                "remove duplicate",
            ],
            vec![
                PortSpec::new("values", Any, "The list to clean").as_list(),
                PortSpec::new(
                    "tolerance",
                    Number,
                    "How close counts as the same (numbers and points)",
                )
                .with_default(Value::Number(1e-6)),
            ],
            vec![
                PortSpec::new("values", Any, "The list without repeats"),
                PortSpec::new("removed", Number, "How many items were removed"),
            ],
        ),
        |args| {
            let tol = num(&args[1][0])?;
            if !(tol >= 0.0 && tol.is_finite()) {
                return Err(format!("tolerance must be 0 or more, got {tol}").into());
            }
            let mut kept: Vec<Value> = Vec::new();
            for v in args[0] {
                if !kept.iter().any(|k| same(k, v, tol)) {
                    kept.push(v.clone());
                }
            }
            let removed = (args[0].len() - kept.len()) as f64;
            Ok(vec![kept, vec![Value::Number(removed)]])
        },
    );

    add_branch(
        c,
        spec(
            "index_of",
            "Index Of",
            "lists",
            "Finds the first number in a list within 0.000001 of the value, returning its position counting from 0. Fails if the value is not found, including in an empty list.",
            &[
                "find",
                "position",
                "search list",
                "locate number",
                "first match",
            ],
            vec![
                PortSpec::new("list", Number, "The list of numbers to search").as_list(),
                PortSpec::new("value", Number, "The number to find"),
            ],
            vec![PortSpec::new(
                "index",
                Number,
                "The first matching position, counting from 0",
            )],
        ),
        |args| {
            let values = numbers(args[0])?;
            let value = num(&args[1][0])?;
            let index = values
                .iter()
                .position(|n| (n - value).abs() <= 1e-6)
                .ok_or_else(|| format!("value {value} not found in the list"))?;
            Ok(vec![vec![Value::Number(index as f64)]])
        },
    );

    // ---- generic: any one type ----

    add_branch(
        c,
        spec(
            "length",
            "List Length",
            "lists",
            "Counts the items in a list of any type.",
            &["count", "how many", "size", "number of items"],
            vec![any_in()],
            vec![PortSpec::new("length", Number, "The number of items")],
        ),
        |args| Ok(vec![vec![Value::Number(args[0].len() as f64)]]),
    );

    add_branch(
        c,
        spec(
            "reverse",
            "Reverse List",
            "lists",
            "Puts the items of a list in the opposite order. Works on any type.",
            &["flip", "backwards", "invert order", "opposite order"],
            vec![any_in()],
            vec![PortSpec::new("values", Any, "The reversed list")],
        ),
        |args| Ok(vec![args[0].iter().rev().cloned().collect()]),
    );

    add_branch(
        c,
        spec(
            "list_item",
            "List Item",
            "lists",
            "Picks one item from a list of any type by its position, counting from 0. With wrap on, positions past the end wrap around and negative positions count from the end. With wrap off, a position outside the list is an error.",
            &["pick", "get item", "index", "nth", "element at"],
            vec![
                any_in(),
                PortSpec::new("index", Number, "Position, counting from 0 (whole number)")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("wrap", Bool, "Wrap positions outside the list")
                    .with_default(Value::Bool(true)),
            ],
            vec![PortSpec::new("item", Any, "The chosen item")],
        ),
        |args| {
            let list = args[0];
            let index = whole(num(&args[1][0])?, "index")?;
            let wrap = boolean(&args[2][0])?;
            if list.is_empty() {
                return Err("cannot pick from an empty list".into());
            }
            let n = list.len() as i64;
            let pos = if wrap {
                index.rem_euclid(n)
            } else if (0..n).contains(&index) {
                index
            } else {
                return Err(format!("index {index} is outside a list of {n} items").into());
            };
            Ok(vec![vec![list[pos as usize].clone()]])
        },
    );

    add_branch(
        c,
        spec(
            "shift",
            "Shift List",
            "lists",
            "Moves items of a list of any type toward the start by the offset. With wrap on, items that fall off the front reappear at the end. With wrap off, a positive offset drops that many items from the start and a negative offset drops that many from the end.",
            &["rotate", "cycle", "offset list", "move items", "skip"],
            vec![
                any_in(),
                PortSpec::new("offset", Number, "How far to shift (whole number)")
                    .with_default(Value::Number(1.0)),
                PortSpec::new("wrap", Bool, "Wrap items around instead of dropping them")
                    .with_default(Value::Bool(true)),
            ],
            vec![PortSpec::new("values", Any, "The shifted list")],
        ),
        |args| {
            let list = args[0];
            let offset = whole(num(&args[1][0])?, "offset")?;
            let wrap = boolean(&args[2][0])?;
            let n = list.len() as i64;
            if n == 0 {
                return Ok(vec![Vec::new()]);
            }
            let out: Vec<Value> = if wrap {
                let k = offset.rem_euclid(n) as usize;
                list[k..].iter().chain(&list[..k]).cloned().collect()
            } else if offset >= 0 {
                list.iter().skip(offset as usize).cloned().collect()
            } else {
                let keep = (n + offset).max(0) as usize;
                list[..keep].to_vec()
            };
            Ok(vec![out])
        },
    );

    add_branch(
        c,
        spec(
            "take",
            "Take First",
            "lists",
            "Keeps the first items of a list of any type. If the list is shorter than the count, all of it is kept.",
            &["first n", "head", "limit", "truncate", "sub list", "trim"],
            vec![
                any_in(),
                PortSpec::new("count", Number, "How many items to keep (whole, 0 or more)")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("values", Any, "The first items")],
        ),
        |args| {
            let n = whole(num(&args[1][0])?, "count")?;
            if n < 0 {
                return Err(format!("count must be 0 or more, got {n}").into());
            }
            Ok(vec![args[0].iter().take(n as usize).cloned().collect()])
        },
    );

    add_branch(
        c,
        spec(
            "tally",
            "Tally",
            "lists",
            "Counts how many times each distinct number appears in a list. Numbers within 0.000001 of each other count as the same. Gives the distinct values from smallest to largest and, in the same order, how many times each occurs. Use it to see how many different sizes a design needs and how many of each.",
            &[
                "count each",
                "how many of each",
                "histogram",
                "frequency",
                "group and count",
                "distinct sizes",
                "unique counts",
                "bill of quantities",
            ],
            vec![numbers_in()],
            vec![
                PortSpec::new("values", Number, "The distinct numbers, smallest first"),
                PortSpec::new(
                    "counts",
                    Number,
                    "How many times each one appears, in the same order",
                ),
            ],
        ),
        |args| {
            let mut n = numbers(args[0])?;
            n.sort_by(|a, b| a.total_cmp(b));
            let mut values: Vec<f64> = Vec::new();
            let mut counts: Vec<f64> = Vec::new();
            for x in n {
                match values.last() {
                    Some(&last) if (x - last).abs() <= 1e-6 => *counts.last_mut().unwrap() += 1.0,
                    _ => {
                        values.push(x);
                        counts.push(1.0);
                    }
                }
            }
            Ok(vec![
                values.into_iter().map(Value::Number).collect(),
                counts.into_iter().map(Value::Number).collect(),
            ])
        },
    );

    add_branch(
        c,
        spec(
            "median",
            "Median",
            "lists",
            "The middle value of a list of numbers. For an even count it is the mean of the two middle values. Fails on an empty list.",
            &[
                "middle value",
                "50th percentile",
                "typical value",
                "statistics",
            ],
            vec![numbers_in()],
            vec![PortSpec::new("median", Number, "The median")],
        ),
        |args| {
            let mut n = numbers(args[0])?;
            if n.is_empty() {
                return Err("cannot take the median of an empty list".into());
            }
            n.sort_by(|a, b| a.total_cmp(b));
            let m = n.len() / 2;
            let v = if n.len() % 2 == 1 {
                n[m]
            } else {
                (n[m - 1] + n[m]) / 2.0
            };
            Ok(vec![vec![Value::Number(v)]])
        },
    );

    add_branch(
        c,
        spec(
            "standard_deviation",
            "Standard Deviation",
            "lists",
            "How spread out a list of numbers is: the population standard deviation (the square root of the mean squared distance from the average). One item gives 0. Fails on an empty list.",
            &[
                "spread",
                "variation",
                "deviation",
                "sigma",
                "statistics",
                "variance",
            ],
            vec![numbers_in()],
            vec![PortSpec::new(
                "deviation",
                Number,
                "The population standard deviation",
            )],
        ),
        |args| {
            let n = numbers(args[0])?;
            if n.is_empty() {
                return Err("cannot take the standard deviation of an empty list".into());
            }
            let mean = n.iter().sum::<f64>() / n.len() as f64;
            let var = n.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n.len() as f64;
            Ok(vec![vec![Value::Number(var.sqrt())]])
        },
    );

    add_branch(
        c,
        spec(
            "sub_list",
            "Sub List",
            "lists",
            "Takes a run of items from a list of any type: count items starting at position start (the first item is position 0). It is an error if the run goes past the end of the list.",
            &[
                "slice",
                "range of items",
                "portion of list",
                "cut list",
                "section",
                "chunk",
            ],
            vec![
                any_in(),
                PortSpec::new(
                    "start",
                    Number,
                    "Position of the first item to keep (whole, 0 or more)",
                )
                .with_default(Value::Number(0.0)),
                PortSpec::new("count", Number, "How many items to keep (whole, 0 or more)")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("values", Any, "The selected items")],
        ),
        |args| {
            let start = whole(num(&args[1][0])?, "start")?;
            let count = whole(num(&args[2][0])?, "count")?;
            if start < 0 || count < 0 {
                return Err(format!(
                    "start and count must be 0 or more, got start {start} and count {count}"
                )
                .into());
            }
            let len = args[0].len() as i64;
            if start + count > len {
                return Err(format!("the list has {len} items, so start {start} with count {count} runs past the end").into());
            }
            Ok(vec![
                args[0][start as usize..(start + count) as usize].to_vec(),
            ])
        },
    );

    add_branch(
        c,
        spec(
            "merge",
            "Merge Lists",
            "lists",
            "Joins two lists of the same type into one, the first list followed by the second.",
            &["join", "concatenate", "append", "combine lists", "chain"],
            vec![
                PortSpec::new("a", Any, "The first list").as_list(),
                PortSpec::new("b", Any, "The second list").as_list(),
            ],
            vec![PortSpec::new("values", Any, "The joined list")],
        ),
        |args| Ok(vec![args[0].iter().chain(args[1]).cloned().collect()]),
    );

    add_branch(
        c,
        spec(
            "cull_pattern",
            "Cull Pattern",
            "lists",
            "Keeps the items of a list where a true/false pattern says true. The pattern repeats if it is shorter than the list.",
            &[
                "filter",
                "keep every other",
                "mask",
                "remove items",
                "select by pattern",
                "alternate",
            ],
            vec![
                any_in(),
                PortSpec::new("pattern", Bool, "true keeps an item, false removes it").as_list(),
            ],
            vec![PortSpec::new("values", Any, "The items that were kept")],
        ),
        |args| {
            let mask: Vec<bool> = args[1].iter().map(boolean).collect::<Result<_, _>>()?;
            if mask.is_empty() {
                return Err("the pattern is empty".into());
            }
            let kept = args[0]
                .iter()
                .enumerate()
                .filter(|(i, _)| mask[i % mask.len()])
                .map(|(_, v)| v.clone())
                .collect();
            Ok(vec![kept])
        },
    );

    // Item mode, generic: one value repeated.
    add(
        c,
        spec(
            "repeat",
            "Repeat",
            "lists",
            "Makes a list by repeating a value of any type. Given several values, each one is repeated in turn.",
            &["duplicate", "copies", "fill", "clone", "multiple times"],
            vec![
                PortSpec::new("data", Any, "The value to repeat"),
                PortSpec::new("count", Number, "How many copies (whole, 0 to 1000000)")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("values", Any, "The copies")],
        ),
        |args| {
            let n = whole(num(&args[1])?, "count")?;
            if !(0..=1_000_000).contains(&n) {
                return Err(format!("count must be from 0 to 1000000, got {n}").into());
            }
            Ok(vec![vec![args[0].clone(); n as usize]])
        },
    );
}
