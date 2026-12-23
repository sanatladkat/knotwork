//! Nesting rectangles on sheets: no overlaps, nothing off the sheet, the gap kept, honest counts.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run_all(inputs: Json) -> Result<Vec<Vec<Json>>, String> {
    let g = GraphFile::from_json_str(
        &json!({"nodes": [{"id":"n","component":"nest_rectangles","inputs":inputs}], "wires": []})
            .to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())?;
    Ok(ev.outputs["n"]
        .iter()
        .map(|port| {
            port.branches()
                .values()
                .flatten()
                .map(|v| v.to_json())
                .collect()
        })
        .collect())
}

struct Nested {
    x: Vec<f64>,
    y: Vec<f64>,
    sheet: Vec<usize>,
    w: Vec<f64>,
    h: Vec<f64>,
    turned: Vec<bool>,
    sheets: usize,
    used: f64,
    waste: f64,
}

fn col(o: &[Vec<Json>], i: usize) -> Vec<f64> {
    o[i].iter().map(|v| v.as_f64().unwrap()).collect()
}

#[allow(clippy::too_many_arguments)]
fn nest(widths: &[f64], heights: &[f64], sw: f64, sh: f64, gap: f64, rotate: bool) -> Nested {
    let o = run_all(json!({"widths": widths, "heights": heights, "sheet_width": sw, "sheet_height": sh, "gap": gap, "rotate": rotate})).unwrap();
    Nested {
        x: col(&o, 0),
        y: col(&o, 1),
        sheet: col(&o, 2).iter().map(|v| *v as usize).collect(),
        w: col(&o, 3),
        h: col(&o, 4),
        turned: col(&o, 5).iter().map(|v| *v == 1.0).collect(),
        sheets: col(&o, 6)[0] as usize,
        used: col(&o, 7)[0],
        waste: col(&o, 8)[0],
    }
}

/// The promise: inside the sheet, no overlap on the same sheet, the gap kept, and the sizes are
/// the input sizes (swapped only when turned).
fn check_valid(n: &Nested, widths: &[f64], heights: &[f64], sw: f64, sh: f64, gap: f64) {
    let t = 1e-6;
    for i in 0..widths.len() {
        let (w, h) = if n.turned[i] {
            (heights[i], widths[i])
        } else {
            (widths[i], heights[i])
        };
        assert!(
            (n.w[i] - w).abs() < t && (n.h[i] - h).abs() < t,
            "part {i} size changed"
        );
        assert!(
            n.sheet[i] < n.sheets,
            "part {i} is on sheet {} of {}",
            n.sheet[i],
            n.sheets
        );
        assert!(
            n.x[i] >= -t && n.y[i] >= -t,
            "part {i} starts off the sheet"
        );
        assert!(
            n.x[i] + n.w[i] <= sw + t && n.y[i] + n.h[i] <= sh + t,
            "part {i} runs off the sheet"
        );
        for j in (i + 1)..widths.len() {
            if n.sheet[i] != n.sheet[j] {
                continue;
            }
            let apart_x =
                n.x[i] + n.w[i] + gap <= n.x[j] + t || n.x[j] + n.w[j] + gap <= n.x[i] + t;
            let apart_y =
                n.y[i] + n.h[i] + gap <= n.y[j] + t || n.y[j] + n.h[j] + gap <= n.y[i] + t;
            assert!(
                apart_x || apart_y,
                "parts {i} and {j} overlap or are closer than the gap"
            );
        }
    }
}

#[test]
fn four_squares_fill_one_sheet_and_a_fifth_needs_a_second() {
    let n = nest(&[50.0; 4], &[50.0; 4], 100.0, 100.0, 0.0, false);
    assert_eq!(n.sheets, 1);
    assert!((n.used - 1.0).abs() < 1e-12 && n.waste.abs() < 1e-9);
    check_valid(&n, &[50.0; 4], &[50.0; 4], 100.0, 100.0, 0.0);
    let m = nest(&[50.0; 5], &[50.0; 5], 100.0, 100.0, 0.0, false);
    assert_eq!(m.sheets, 2);
    assert!((m.used - 5.0 * 2500.0 / 20000.0).abs() < 1e-12);
    assert!((m.waste - 7500.0).abs() < 1e-9);
}

#[test]
fn the_gap_takes_space() {
    // two 50-wide parts fit side by side on 100, but not with a gap of 1
    assert_eq!(
        nest(&[50.0, 50.0], &[50.0, 50.0], 100.0, 50.0, 0.0, false).sheets,
        1
    );
    let n = nest(&[50.0, 50.0], &[50.0, 50.0], 100.0, 50.0, 1.0, false);
    assert_eq!(n.sheets, 2);
    check_valid(&n, &[50.0, 50.0], &[50.0, 50.0], 100.0, 50.0, 1.0);
}

#[test]
fn turning_a_part_can_save_a_sheet() {
    // three 10 by 90 strips on a 100 by 30 sheet only fit if turned
    let (w, h) = ([10.0; 3], [90.0; 3]);
    let n = nest(&w, &h, 100.0, 30.0, 0.0, true);
    assert_eq!(n.sheets, 1);
    assert!(n.turned.iter().all(|t| *t));
    check_valid(&n, &w, &h, 100.0, 30.0, 0.0);
    let err =
        run_all(json!({"widths": w, "heights": h, "sheet_width": 100.0, "sheet_height": 30.0}))
            .unwrap_err();
    assert!(
        err.contains("item 0 is 10 by 90") && err.contains("turn on rotate"),
        "{err}"
    );
}

#[test]
fn nothing_overlaps_or_leaves_the_sheet_over_many_random_inputs() {
    let mut seed: u64 = 987654321;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) as f64) / (1u64 << 31) as f64
    };
    for case in 0..200 {
        let (sw, sh) = (100.0 + next() * 200.0, 80.0 + next() * 120.0);
        let count = 1 + (next() * 79.0) as usize;
        let gap = if case % 3 == 0 { 0.0 } else { next() * 3.0 };
        let rotate = case % 2 == 0;
        let w: Vec<f64> = (0..count)
            .map(|_| 5.0 + next() * (sw - 5.0).min(70.0))
            .collect();
        let h: Vec<f64> = (0..count)
            .map(|_| 5.0 + next() * (sh - 5.0).min(70.0))
            .collect();
        let n = nest(&w, &h, sw, sh, gap, rotate);
        check_valid(&n, &w, &h, sw, sh, gap);
        let area: f64 = w.iter().zip(&h).map(|(a, b)| a * b).sum();
        assert!(
            n.sheets as f64 >= (area / (sw * sh)).ceil() - 1e-9,
            "case {case}: {} sheets for {} sheets of area",
            n.sheets,
            area / (sw * sh)
        );
        assert!((n.used - area / (n.sheets as f64 * sw * sh)).abs() < 1e-9);
        if case % 25 == 0 {
            let again = nest(&w, &h, sw, sh, gap, rotate);
            assert_eq!(
                (n.x.clone(), n.y.clone(), n.sheet.clone()),
                (again.x, again.y, again.sheet)
            );
        }
    }
}

#[test]
fn errors_say_what_is_wrong() {
    let ok = |extra: Json| {
        let mut base = json!({"widths": [10.0, 20.0], "heights": [10.0, 20.0], "sheet_width": 100.0, "sheet_height": 100.0});
        for (k, v) in extra.as_object().unwrap() {
            base[k] = v.clone();
        }
        run_all(base)
    };
    assert!(
        ok(json!({"heights": [10.0]}))
            .unwrap_err()
            .contains("widths has 2 items but heights has 1")
    );
    assert!(
        ok(json!({"widths": [10.0, 0.0]}))
            .unwrap_err()
            .contains("item 1 is 0 by 20")
    );
    assert!(
        ok(json!({"widths": []}))
            .unwrap_err()
            .contains("nothing to place")
    );
    assert!(
        ok(json!({"sheet_width": 0.0}))
            .unwrap_err()
            .contains("sheet must be above 0")
    );
    assert!(
        ok(json!({"gap": -1.0}))
            .unwrap_err()
            .contains("gap must be 0 or more")
    );
    assert!(
        ok(json!({"widths": [10.0, 150.0]}))
            .unwrap_err()
            .contains("item 1 is 150 by 20 and does not fit")
    );
    assert!(run_all(json!({"widths": vec![5.0; 501], "heights": vec![5.0; 501], "sheet_width": 100.0, "sheet_height": 100.0})).unwrap_err().contains("at most 500"));
}

#[test]
fn a_big_job_finishes() {
    let w: Vec<f64> = (0..400).map(|i| 20.0 + (i % 13) as f64 * 7.0).collect();
    let h: Vec<f64> = (0..400).map(|i| 15.0 + (i % 11) as f64 * 9.0).collect();
    let started = std::time::Instant::now();
    let n = nest(&w, &h, 1220.0, 610.0, 3.0, true);
    check_valid(&n, &w, &h, 1220.0, 610.0, 3.0);
    eprintln!(
        "400 parts: {} sheets, {:.0}% used, in {:?}",
        n.sheets,
        n.used * 100.0,
        started.elapsed()
    );
}
