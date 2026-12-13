use knotwork_bench::{Outcome, load_tasks, score_all, score_graph};
use knotwork_components::standard_catalog;
use std::path::Path;

fn tasks() -> Vec<knotwork_bench::Task> {
    load_tasks(Path::new("../../bench/tasks.json")).unwrap()
}

#[test]
fn every_reference_answer_scores_correct() {
    let catalog = standard_catalog();
    let tasks = tasks();
    assert!(tasks.len() >= 16);
    for t in &tasks {
        let o = score_graph(t, &catalog, &t.reference.to_string());
        assert_eq!(o, Outcome::Correct, "task {}", t.id);
    }
}

#[test]
fn task_ids_are_unique() {
    let tasks = tasks();
    let mut ids: Vec<_> = tasks.iter().map(|t| t.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), tasks.len());
}

#[test]
fn each_failure_kind_is_told_apart() {
    let catalog = standard_catalog();
    let t = tasks().into_iter().find(|t| t.id == "remainder").unwrap();

    let wrong =
        r#"{"nodes":[{"id":"result","component":"modulo","inputs":{"a":17,"b":4}}],"wires":[]}"#;
    assert!(matches!(
        score_graph(&t, &catalog, wrong),
        Outcome::Wrong(_)
    ));

    let made_up =
        r#"{"nodes":[{"id":"result","component":"remainder_of","inputs":{}}],"wires":[]}"#;
    assert!(matches!(
        score_graph(&t, &catalog, made_up),
        Outcome::Hallucinated(_)
    ));

    let bad_port =
        r#"{"nodes":[{"id":"result","component":"modulo","inputs":{"x":1}}],"wires":[]}"#;
    assert!(matches!(
        score_graph(&t, &catalog, bad_port),
        Outcome::Invalid(_)
    ));

    assert!(matches!(
        score_graph(&t, &catalog, "not json"),
        Outcome::Unreadable(_)
    ));

    let misnamed =
        r#"{"nodes":[{"id":"out","component":"modulo","inputs":{"a":17,"b":5}}],"wires":[]}"#;
    assert!(matches!(
        score_graph(&t, &catalog, misnamed),
        Outcome::Wrong(_)
    ));
}

#[test]
fn a_directory_of_answers_is_scored_with_missing_ones_counted() {
    let dir = std::env::temp_dir().join(format!("knotwork-bench-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let tasks = tasks();
    for t in tasks.iter().take(3) {
        std::fs::write(dir.join(format!("{}.json", t.id)), t.reference.to_string()).unwrap();
    }
    let report = score_all(&tasks, &standard_catalog(), &dir);
    let c = report.counts();
    assert_eq!(c.correct, 3);
    assert_eq!(c.missing, tasks.len() - 3);
    assert!(
        report.render().contains("3 of 16 correct")
            || report
                .render()
                .contains(&format!("3 of {} correct", tasks.len()))
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn every_v2_reference_answer_scores_correct() {
    let catalog = standard_catalog();
    let tasks = load_tasks(Path::new("../../bench/tasks_v2.json")).unwrap();
    assert_eq!(tasks.len(), 10);
    for t in &tasks {
        let o = score_graph(t, &catalog, &t.reference.to_string());
        assert_eq!(o, Outcome::Correct, "task {}", t.id);
    }
}
