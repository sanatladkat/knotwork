//! Components that take a whole list (branch mode). They work on lists of numbers for now.

use crate::{add_branch, boolean, num, numbers, spec, whole};
use gh_core::{
    Catalog, PortSpec, Value,
    ValueType::{Bool, Number},
};

fn values_in() -> PortSpec {
    PortSpec::new("values", Number, "The list of numbers").as_list()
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
            vec![values_in()],
            vec![PortSpec::new("total", Number, "The sum")],
        ),
        |args| Ok(vec![vec![Value::Number(numbers(args[0])?.iter().sum())]]),
    );

    add_branch(
        c,
        spec(
            "length",
            "List Length",
            "lists",
            "Counts the items in a list.",
            &["count", "how many", "size", "number of items"],
            vec![values_in()],
            vec![PortSpec::new("length", Number, "The number of items")],
        ),
        |args| Ok(vec![vec![Value::Number(args[0].len() as f64)]]),
    );

    add_branch(
        c,
        spec(
            "average",
            "Average",
            "lists",
            "The mean of the numbers in a list. Fails on an empty list.",
            &["mean", "midpoint of values", "typical value"],
            vec![values_in()],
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
            "reverse",
            "Reverse List",
            "lists",
            "Puts the items of a list in the opposite order.",
            &["flip", "backwards", "invert order", "opposite order"],
            vec![values_in()],
            vec![PortSpec::new("values", Number, "The reversed list")],
        ),
        |args| Ok(vec![args[0].iter().rev().cloned().collect()]),
    );

    add_branch(
        c,
        spec(
            "sort",
            "Sort List",
            "lists",
            "Sorts a list of numbers from smallest to largest.",
            &["order", "ascending", "rank", "arrange"],
            vec![values_in()],
            vec![PortSpec::new("values", Number, "The sorted list")],
        ),
        |args| {
            let mut n = numbers(args[0])?;
            n.sort_by(|a, b| a.partial_cmp(b).expect("numbers are finite"));
            Ok(vec![n.into_iter().map(Value::Number).collect()])
        },
    );

    add_branch(
        c,
        spec(
            "list_item",
            "List Item",
            "lists",
            "Picks one item from a list by its position, counting from 0. With wrap on, positions past the end wrap around and negative positions count from the end. With wrap off, a position outside the list is an error.",
            &["pick", "get item", "index", "nth", "element at"],
            vec![
                values_in(),
                PortSpec::new("index", Number, "Position, counting from 0 (whole number)")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("wrap", Bool, "Wrap positions outside the list")
                    .with_default(Value::Bool(true)),
            ],
            vec![PortSpec::new("item", Number, "The chosen item")],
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
            "Moves items toward the start of a list by the offset. With wrap on, items that fall off the front reappear at the end. With wrap off, a positive offset drops that many items from the start and a negative offset drops that many from the end.",
            &["rotate", "cycle", "offset list", "move items", "skip"],
            vec![
                values_in(),
                PortSpec::new("offset", Number, "How far to shift (whole number)")
                    .with_default(Value::Number(1.0)),
                PortSpec::new("wrap", Bool, "Wrap items around instead of dropping them")
                    .with_default(Value::Bool(true)),
            ],
            vec![PortSpec::new("values", Number, "The shifted list")],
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
}
