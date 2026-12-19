use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_knotwork"))
}

fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

fn stdout(cmd: &mut Command) -> (bool, String, String) {
    let o = cmd.output().expect("binary runs");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn runs_the_hello_example() {
    let (ok, out, err) = stdout(bin().arg("run").arg(example("hello.json")));
    assert!(ok, "{err}");
    // 6 points, (0,3,0) .. (10,3,0); distance from the origin is sqrt(x^2 + 9)
    assert!(out.contains("dist (distance)"), "{out}");
    assert!(
        out.contains("3, 3.605551, 5, 6.708204, 8.544004, 10.440307"),
        "{out}"
    );
    assert!(out.contains("seg (line)"), "{out}");
}

#[test]
fn json_output_is_valid_json() {
    let (ok, out, err) = stdout(bin().args(["run"]).arg(example("hello.json")).arg("--json"));
    assert!(ok, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
    let d = &v["dist"]["distance"]["{0}"];
    assert_eq!(d.as_array().unwrap().len(), 6);
}

#[test]
fn search_and_describe_work() {
    let (ok, out, _) = stdout(bin().args(["components", "search", "divide", "evenly"]));
    assert!(ok);
    assert!(out.lines().next().unwrap().starts_with("range"), "{out}");
    let (ok, out, _) = stdout(bin().args(["components", "describe", "range", "--json"]));
    assert!(ok);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["inputs"][2]["name"], "steps");
}

#[test]
fn errors_exit_nonzero_with_a_clear_message() {
    let (ok, _, err) = stdout(bin().args(["components", "describe", "loft"]));
    assert!(!ok);
    assert!(err.contains("no component 'loft'"), "{err}");
    let (ok, _, err) = stdout(bin().args(["run", "does-not-exist.json"]));
    assert!(!ok);
    assert!(err.contains("cannot read"), "{err}");
}

#[test]
fn running_the_polyline_example_gives_hand_checked_numbers() {
    let (ok, out, err) = stdout(
        bin()
            .args(["run"])
            .arg(example("polyline_stats.json"))
            .arg("--json"),
    );
    assert!(ok, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
    // Line (0,0,0)->(12,5,0) has length 13; six segments give x = 0,2,...,12 (7 points).
    assert_eq!(v["len"]["length"]["{0}"][0], 13.0);
    assert_eq!(v["total_x"]["total"]["{0}"][0], 42.0);
    assert_eq!(v["mean_x"]["average"]["{0}"][0], 6.0);
    assert_eq!(v["count"]["length"]["{0}"][0], 7.0);
    assert_eq!(v["last_x"]["item"]["{0}"][0], 12.0);
}

#[test]
fn generic_example_filters_points_and_describe_explains_any() {
    let (ok, out, err) = stdout(
        bin()
            .args(["run"])
            .arg(example("filter_points.json"))
            .arg("--json"),
    );
    assert!(ok, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
    // x = 0,2,4,6,8,10; only 6, 8 and 10 are larger than 4.
    assert_eq!(v["how_many"]["length"]["{0}"][0], 3.0);
    assert_eq!(
        v["farthest"]["item"]["{0}"][0],
        serde_json::json!([10.0, 0.0, 0.0])
    );

    let (ok, out, _) = stdout(bin().args(["components", "describe", "reverse"]));
    assert!(ok);
    assert!(
        out.contains("generic: every 'any' port is the same type"),
        "{out}"
    );
    let (ok, out, _) = stdout(bin().args(["components", "describe", "reverse", "--json"]));
    assert!(ok);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["generic"], true);
    assert_eq!(v["inputs"][0]["type"], "any");
}
