//! Validates `schema/binst-metaprotocol.json`: v0 bodies keep validating,
//! v1 process templates (`$defs/process_template_v1`) validate, and
//! malformed v1 bodies are rejected. Also checks that the serde types read
//! the same bodies.

use binst_inscription::{BinstEntity, CatalogRef, parse_binst_body};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// SHA-256 of `assets/steps-catalog.v1.json` in binst-next at 8153468.
const STEPS_CATALOG_SHA256: &str = "d154e01381a683fdca7a024106a99f88251e8727a6397c7bdcaa12605392accb";
const INSTITUTION_ID: &str = "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890i0";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn validator() -> jsonschema::Validator {
    let schema = read_json(&root().join("schema/binst-metaprotocol.json"));
    jsonschema::validator_for(&schema).expect("schema compiles")
}

fn errors(v: &jsonschema::Validator, body: &Value) -> Vec<String> {
    v.iter_errors(body).map(|e| format!("{} at {}", e, e.instance_path())).collect()
}

fn assert_valid(v: &jsonschema::Validator, body: &Value, what: &str) {
    let errs = errors(v, body);
    assert!(errs.is_empty(), "{what} should validate: {errs:#?}");
}

fn assert_invalid(v: &jsonschema::Validator, body: &Value, what: &str) {
    assert!(!v.is_valid(body), "{what} should be rejected");
}

fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
}

/// The Example Institution drafts with `{{institution_id}}` filled in. Other
/// placeholders sit inside `params`, which the schema leaves to the catalog.
fn drafts() -> Vec<(String, Value)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/example-institution");
    let files = json_files(&dir);
    assert_eq!(files.len(), 6, "six Example Institution template drafts");
    files
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap().replace("{{institution_id}}", INSTITUTION_ID);
            (p.file_name().unwrap().to_string_lossy().into_owned(), serde_json::from_str(&text).unwrap())
        })
        .collect()
}

fn pin_catalog(mut body: Value) -> Value {
    let id = body["catalog"].as_str().expect("draft cites the catalog by bare ID").to_string();
    body["catalog"] = json!({ "id": id, "sha256": STEPS_CATALOG_SHA256 });
    body
}

/// A minimal valid v1 template to break in the rejection tests.
fn v1() -> Value {
    json!({
        "v": 1,
        "type": "process_template",
        "name": "dues",
        "institution_id": INSTITUTION_ID,
        "catalog": { "id": "binst-steps@1", "sha256": STEPS_CATALOG_SHA256 },
        "steps": [
            { "name": "zap", "action_type": "payment", "step": "nostr.zap@1",
              "role": "example-member", "params": { "amount_msat": 21000 } },
            { "name": "ack", "action_type": "approval" }
        ]
    })
}

// ── v0 unchanged ─────────────────────────────────────────────────

/// Examples the v0 schema already rejected before v1 was added. They are
/// left as they are here (the v0 schema does not change) and listed as
/// follow-ups: `state_digest.json` sets `"prev_digest": null`, but the
/// schema types `prev_digest` as an inscription ID string.
const KNOWN_INVALID_EXAMPLES: [&str; 1] = ["state_digest.json"];

#[test]
fn every_schema_example_validates() {
    let v = validator();
    let files = json_files(&root().join("schema/examples"));
    assert!(files.len() >= 6);
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        if KNOWN_INVALID_EXAMPLES.contains(&name.as_str()) {
            assert_invalid(&v, &read_json(&f), &name);
            continue;
        }
        assert_valid(&v, &read_json(&f), &name);
    }
}

#[test]
fn v0_template_still_validates_and_rejects_v1_fields() {
    let v = validator();
    let v0 = json!({
        "v": 0, "type": "process_template", "name": "KYC",
        "institution_id": INSTITUTION_ID,
        "steps": [{ "name": "Upload", "action_type": "upload" }, { "name": "Sign" }]
    });
    assert_valid(&v, &v0, "v0 template");

    // v0 stays exactly as it was: catalog fields are not v0 fields.
    let mut with_step = v0.clone();
    with_step["steps"][0]["step"] = json!("nostr.zap@1");
    assert_invalid(&v, &with_step, "v0 template with a catalog step");
    let mut with_catalog = v0.clone();
    with_catalog["catalog"] = json!({ "id": "binst-steps@1", "sha256": STEPS_CATALOG_SHA256 });
    assert_invalid(&v, &with_catalog, "v0 template with a catalog");
}

#[test]
fn only_templates_have_a_v1() {
    let v = validator();
    let mut inst = read_json(&root().join("schema/examples/institution.json"));
    assert_valid(&v, &inst, "v0 institution");
    inst["v"] = json!(1);
    assert_invalid(&v, &inst, "v1 institution");
}

// ── v1 templates ─────────────────────────────────────────────────

#[test]
fn every_example_institution_draft_validates_once_the_catalog_is_pinned() {
    let v = validator();
    for (name, draft) in drafts() {
        assert_eq!(draft["v"], json!(1), "{name}");
        // As drafted, `catalog` is the bare ID, which does not pin the catalog.
        assert_invalid(&v, &draft, &format!("{name} with an unpinned catalog"));
        assert_valid(&v, &pin_catalog(draft), &name);
    }
}

#[test]
fn every_example_institution_draft_parses() {
    for (name, draft) in drafts() {
        for body in [draft.clone(), pin_catalog(draft)] {
            let BinstEntity::ProcessTemplate(t) = parse_binst_body(&body.to_string()).unwrap() else {
                panic!("{name}: not a process template");
            };
            assert_eq!(t.v, 1, "{name}");
            assert_eq!(t.catalog.as_ref().map(CatalogRef::id), Some("binst-steps@1"), "{name}");
            assert!(!t.steps.is_empty(), "{name}");
            for s in &t.steps {
                assert!(s.is_catalog_step(), "{name}: {}", s.name);
                assert!(s.role.is_some() && s.action_type.is_some(), "{name}: {}", s.name);
            }
        }
    }
}

#[test]
fn v1_mixes_catalog_and_plain_steps() {
    assert_valid(&validator(), &v1(), "v1 with a catalog step and a plain step");
}

#[test]
fn malformed_v1_is_rejected() {
    let v = validator();
    let cases: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
        ("unknown top-level field", Box::new(|b| b["catalog_sha256"] = json!(STEPS_CATALOG_SHA256))),
        ("unknown step field", Box::new(|b| b["steps"][0]["verify"] = json!("C"))),
        ("catalog step without role", Box::new(|b| { b["steps"][0].as_object_mut().unwrap().remove("role"); })),
        ("role without step", Box::new(|b| { b["steps"][0].as_object_mut().unwrap().remove("step"); })),
        ("step without action_type", Box::new(|b| { b["steps"][0].as_object_mut().unwrap().remove("action_type"); })),
        ("plain step without action_type", Box::new(|b| { b["steps"][1].as_object_mut().unwrap().remove("action_type"); })),
        ("no catalog step at all", Box::new(|b| { b["steps"] = json!([{ "name": "ack", "action_type": "approval" }]); })),
        ("v = 2", Box::new(|b| b["v"] = json!(2))),
        ("v = 0 with v1 fields", Box::new(|b| b["v"] = json!(0))),
        ("v as a string", Box::new(|b| b["v"] = json!("1"))),
        ("missing catalog", Box::new(|b| { b.as_object_mut().unwrap().remove("catalog"); })),
        ("bare catalog ID", Box::new(|b| b["catalog"] = json!("binst-steps@1"))),
        ("catalog without sha256", Box::new(|b| b["catalog"] = json!({ "id": "binst-steps@1" }))),
        ("uppercase catalog sha256", Box::new(|b| b["catalog"]["sha256"] = json!(STEPS_CATALOG_SHA256.to_uppercase()))),
        ("unknown catalog field", Box::new(|b| b["catalog"]["url"] = json!("https://example.invalid"))),
        ("step ID without a version", Box::new(|b| b["steps"][0]["step"] = json!("nostr.zap"))),
        ("step ID in an unknown family", Box::new(|b| b["steps"][0]["step"] = json!("evm.pay@1"))),
        ("role that is not a slug", Box::new(|b| b["steps"][0]["role"] = json!("Example Member"))),
        ("params that are not an object", Box::new(|b| b["steps"][0]["params"] = json!([]))),
        ("unknown action_type", Box::new(|b| b["steps"][0]["action_type"] = json!("zap"))),
        ("bad institution_id", Box::new(|b| b["institution_id"] = json!("{{institution_id}}"))),
        ("no steps", Box::new(|b| b["steps"] = json!([]))),
    ];
    for (what, break_it) in cases {
        let mut body = v1();
        break_it(&mut body);
        assert_invalid(&v, &body, what);
    }
    // A catalog step whose type has no params may leave `params` out.
    let mut body = v1();
    body["steps"][0].as_object_mut().unwrap().remove("params");
    assert_valid(&v, &body, "catalog step without params");

    // The catalog may name its inscription once the catalog is inscribed (S5).
    let mut body = v1();
    body["catalog"]["inscription_id"] = json!(INSTITUTION_ID);
    assert_valid(&v, &body, "catalog with inscription_id");
}
