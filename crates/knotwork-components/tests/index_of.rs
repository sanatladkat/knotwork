use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::json;

fn find(list: &[f64], value: f64) -> Result<f64, String> {
    let graph = GraphFile::from_json_str(&json!({"nodes": [{"id": "find", "component": "index_of", "inputs": {"list": list, "value": value}}]}).to_string()).unwrap();
    let result = evaluate(&graph, &standard_catalog()).map_err(|e| e.to_string())?;
    Ok(result.outputs["find"][0]
        .branches()
        .values()
        .next()
        .unwrap()[0]
        .to_json()
        .as_f64()
        .unwrap())
}

#[test]
fn first_match_wins_even_when_a_later_match_is_exact() {
    assert_eq!(find(&[7.0, 2.0000005, 2.0, 2.0], 2.0).unwrap(), 1.0);
    assert_eq!(find(&[2.0, 2.0], 2.0).unwrap(), 0.0);
}

#[test]
fn last_position_and_single_item_are_found() {
    assert_eq!(find(&[7.0, 8.0, -3.0], -3.0).unwrap(), 2.0);
    assert_eq!(find(&[0.0], 0.0).unwrap(), 0.0);
}

#[test]
fn missing_value_is_named_in_the_error() {
    let error = find(&[1.0, 2.000002], 2.0).unwrap_err();
    assert!(
        error.contains("2") && error.contains("not found"),
        "{error}"
    );
}

#[test]
fn empty_list_reports_the_missing_value() {
    let error = find(&[], 42.0).unwrap_err();
    assert!(
        error.contains("42") && error.contains("not found"),
        "{error}"
    );
}
