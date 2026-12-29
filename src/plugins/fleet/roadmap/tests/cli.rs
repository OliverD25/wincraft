//! `wincraft roadmap show`, from the texts of a project.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{cli, view};
use super::page::{loaded, HOME};
use super::PLAIN;

const NOW: u64 = 1_797_000_000_000;

fn ask(stage: Option<&str>) -> Value {
    let loaded = loaded(PLAIN, None, NOW);
    let view = view::build(&loaded, &None, NOW);
    cli::answer(Path::new(HOME), &loaded, &view, stage)
}

fn stages(reply: &Value) -> Vec<Value> {
    let tracks = reply["data"]["tracks"].as_array().unwrap().iter();
    let stages = tracks.flat_map(|track| track["stages"].as_array().unwrap());
    stages.cloned().collect()
}

#[test]
fn the_current_stage_has_its_points_and_the_others_their_counts() {
    let reply = ask(None);
    assert_eq!(reply["data"]["project"], "weather-api");
    let stages = stages(&reply);
    assert!(stages.len() > 1);
    for stage in &stages {
        let now = stage["state"] == "current";
        assert_eq!(stage.get("done_when").is_some(), now, "{stage}");
        assert!(stage["points"].is_u64());
    }
    let current = stages.iter().find(|stage| stage["state"] == "current");
    assert_eq!(current.unwrap()["id"], json!("3"));
}

#[test]
fn a_named_stage_gives_its_points_and_an_unknown_one_the_known_ids() {
    let first = stages(&ask(None))
        .into_iter()
        .find(|stage| stage["state"] != "current")
        .unwrap();
    let id = first["id"].as_str().unwrap();
    let named = stages(&ask(Some(id)));
    let named = named.iter().find(|stage| stage["id"] == id).unwrap();
    assert!(named["done_when"].is_array());
    let unknown = ask(Some("Z99"));
    assert_eq!(unknown["ok"], false);
    assert!(unknown.to_string().contains(id), "{unknown}");
}
