use knotwork_bench::{load_tasks, score_all};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, tasks, dir] if cmd == "score" => {
            let tasks = load_tasks(Path::new(tasks)).unwrap_or_else(|e| fail(&e));
            let catalog = knotwork_components::standard_catalog();
            let report = score_all(&tasks, &catalog, Path::new(dir));
            print!("{}", report.render());
            if report.counts().correct != tasks.len() {
                std::process::exit(1);
            }
        }
        [cmd, tasks] if cmd == "list" => {
            for t in load_tasks(Path::new(tasks)).unwrap_or_else(|e| fail(&e)) {
                println!("{}\t{}", t.id, t.prompt);
            }
        }
        _ => {
            eprintln!(
                "usage:\n  knotwork-bench list <tasks.json>\n  knotwork-bench score <tasks.json> <answers dir>\n\n\
An answers dir holds one <task id>.json graph per task. The graph must contain a node named \"result\"; its first output is the answer."
            );
            std::process::exit(2);
        }
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(2);
}
