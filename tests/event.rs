//! Contract tests for the `kaya.event/v0` line codec.

use kaya::event::{
    Actor, ActorType, Event, Provenance, SCHEMA_V0, Subject, new_id, parse_line, to_line,
};
use serde_json::{Map, Value, json};

fn record_with(data: &str) -> String {
    format!(
        concat!(
            "{{\"id\":\"01JAV3Z0Y6W4Z5X8B7C6D5E4F3\",",
            "\"schema\":\"kaya.event/v0\",",
            "\"type\":\"experiment.run.completed\",",
            "\"timestamp\":\"2026-11-16T10:00:00Z\",",
            "\"actor\":{{\"type\":\"tool\",\"name\":\"cargo-test\"}},",
            "\"subject\":{{\"type\":\"Run\",\"id\":\"kaya/Run/RUN-001\"}},",
            "\"data\":{data},",
            "\"provenance\":{{\"tool\":\"kaya\",\"version\":\"0.1.0\",\"reference\":\"commit:abc123\"}},",
            "\"artifacts\":[\"reports/run.json\"]}}\n",
        ),
        data = data
    )
}

fn record() -> String {
    record_with(r#"{"passed":3}"#)
}

type Edit = Box<dyn Fn(&mut Map<String, Value>)>;
fn edited(edit: impl FnOnce(&mut Map<String, Value>)) -> String {
    let mut value: Value = serde_json::from_str(&record())
        .unwrap_or_else(|error| panic!("fixture is valid JSON: {error}"));
    edit(
        value
            .as_object_mut()
            .unwrap_or_else(|| panic!("fixture is a JSON object")),
    );
    value.to_string()
}

#[test]
fn well_formed_record_round_trips_byte_identically() -> Result<(), Box<dyn std::error::Error>> {
    let line = record();
    let event = parse_line(&line)?;
    let written = to_line(&event)?;
    assert_eq!(written, line);
    assert_eq!(parse_line(&written)?, event);
    assert_eq!(to_line(&parse_line(&written)?)?, written);

    // The canonical line is newline-terminated; an unterminated line is still
    // accepted on input and canonicalized on the way out.
    let unterminated = line.trim_end_matches('\n');
    assert_eq!(parse_line(unterminated)?, event);
    assert_eq!(to_line(&parse_line(unterminated)?)?, line);
    Ok(())
}

#[test]
fn well_formed_record_validates_every_field() -> Result<(), Box<dyn std::error::Error>> {
    let event = parse_line(&record())?;
    assert_eq!(event.id, "01JAV3Z0Y6W4Z5X8B7C6D5E4F3");
    assert_eq!(event.schema, SCHEMA_V0);
    assert_eq!(event.r#type, "experiment.run.completed");
    assert_eq!(event.timestamp, "2026-11-16T10:00:00Z");
    assert_eq!(event.actor.r#type, ActorType::Tool);
    assert_eq!(event.actor.name, "cargo-test");
    assert_eq!(event.subject.r#type, "Run");
    assert_eq!(event.subject.id, "kaya/Run/RUN-001");
    assert_eq!(event.data, json!({"passed": 3}));
    assert_eq!(event.provenance.tool, "kaya");
    assert_eq!(event.provenance.version, "0.1.0");
    assert_eq!(event.provenance.reference, "commit:abc123");
    assert_eq!(event.artifacts, vec!["reports/run.json".to_owned()]);
    Ok(())
}

#[test]
fn unknown_schema_version_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let line = edited(|record| {
        record.insert("schema".to_owned(), json!("kaya.event/v9"));
    });
    let Err(err) = parse_line(&line) else {
        panic!("unknown schema version is refused");
    };
    assert_eq!(err.label, "kaya.event.schema_version_pinned");
    assert!(err.message.contains("kaya.event/v9"), "{}", err.message);
    assert!(err.message.contains("kaya.event/v0"), "{}", err.message);
    assert_eq!(err.to_string(), format!("{}: {}", err.label, err.message));
    Ok(())
}

#[test]
fn missing_extra_and_unknown_actor_fields_are_refused_by_name()
-> Result<(), Box<dyn std::error::Error>> {
    let cases: [(&str, Edit, &str, &[&str]); 3] = [
        (
            "missing provenance",
            Box::new(|record: &mut Map<String, Value>| {
                record.remove("provenance");
            }),
            "kaya.event.field_set_closed",
            &["provenance", "missing"],
        ),
        (
            "extra field",
            Box::new(|record: &mut Map<String, Value>| {
                record.insert("note".to_owned(), json!("added by hand"));
            }),
            "kaya.event.field_set_closed",
            &["note", "closed"],
        ),
        (
            "unknown actor kind",
            Box::new(|record: &mut Map<String, Value>| {
                let actor = record
                    .get_mut("actor")
                    .and_then(Value::as_object_mut)
                    .unwrap_or_else(|| panic!("fixture actor"));
                actor.insert("type".to_owned(), json!("robot"));
            }),
            "kaya.event.actor_present",
            &["robot", "tool, human, agent"],
        ),
    ];
    for (name, edit, label, needles) in cases {
        let Err(err) = parse_line(&edited(edit)) else {
            panic!("{name} is refused");
        };
        assert_eq!(err.label, label, "{name} carries its label: {label}");
        for needle in needles {
            assert!(
                err.message.contains(needle),
                "{name} names {needle}: {}",
                err.message
            );
        }
    }
    Ok(())
}

#[test]
fn missing_any_required_field_is_refused_by_name() -> Result<(), Box<dyn std::error::Error>> {
    let Err(err) = parse_line(&edited(|record| {
        record.remove("artifacts");
    })) else {
        panic!("record without artifacts is refused");
    };
    assert_eq!(err.label, "kaya.event.field_set_closed");
    assert!(err.message.contains("artifacts"), "{}", err.message);
    Ok(())
}

#[test]
fn bare_and_short_types_are_refused() -> Result<(), Box<dyn std::error::Error>> {
    for bad in [
        "created",
        "run.completed",
        "experiment.run",
        "Experiment.Run.Completed",
        "experiment..completed",
        "experiment.run.Completed",
    ] {
        let line = edited(|record| {
            record.insert("type".to_owned(), json!(bad));
        });
        let Err(err) = parse_line(&line) else {
            panic!("type {bad} should be refused");
        };
        assert_eq!(err.label, "kaya.event.type_namespaced", "type {bad}");
        assert!(err.message.contains(bad), "{}", err.message);
        assert!(
            err.message.contains("experiment.run.completed"),
            "{}",
            err.message
        );
        assert!(
            err.message.contains("verification.acknowledged"),
            "the refusal names the single exception: {}",
            err.message
        );
    }
    Ok(())
}

#[test]
fn canonical_variants_parse_and_non_object_lines_are_refused()
-> Result<(), Box<dyn std::error::Error>> {
    for good in [
        "experiment.run.completed",
        "model.entity.created",
        "verification.acknowledged",
    ] {
        let line = edited(|record| {
            record.insert("type".to_owned(), json!(good));
        });
        let event = parse_line(&line).unwrap_or_else(|_| panic!("type {good} should parse"));
        assert_eq!(event.r#type, good, "type {good} is kept verbatim");
    }

    let offset_line = edited(|record| {
        record.insert("timestamp".to_owned(), json!("2026-11-16T10:00:00+00:00"));
    });
    let offset_event = parse_line(&offset_line)?;
    assert_eq!(
        offset_event.timestamp, "2026-11-16T10:00:00+00:00",
        "an explicit UTC zero offset is kept verbatim"
    );

    let Err(err) = parse_line("[]") else {
        panic!("a non-object line is refused");
    };
    assert_eq!(
        err.label, "kaya.event.record_object",
        "a non-object line names the record_object rule"
    );
    Ok(())
}

#[test]
fn non_utc_and_loose_timestamps_are_refused() -> Result<(), Box<dyn std::error::Error>> {
    for bad in [
        "2026-11-16T10:00:00+02:00",
        "2026-11-16 10:00:00",
        "2026-11-16T10:00:00",
        "16/11/2026",
        "yesterday",
    ] {
        let line = edited(|record| {
            record.insert("timestamp".to_owned(), json!(bad));
        });
        let Err(err) = parse_line(&line) else {
            panic!("timestamp {bad} should be refused");
        };
        assert_eq!(err.label, "kaya.event.timestamp_rfc3339", "timestamp {bad}");
        assert!(err.message.contains(bad), "{}", err.message);
        assert!(err.message.contains("RFC 3339"), "{}", err.message);
    }
    Ok(())
}

#[test]
fn interpretation_fields_are_refused_pointing_at_promotion()
-> Result<(), Box<dyn std::error::Error>> {
    for key in [
        "verdict",
        "conclusion",
        "interpretation",
        "hypothesis_verdict",
        "hypothesis_status",
    ] {
        let data = format!("{{\"{key}\":\"hypothesis-false\"}}");
        let Err(err) = parse_line(&record_with(&data)) else {
            panic!("data.{key} should be refused");
        };
        assert_eq!(err.label, "kaya.event.observation_only", "data.{key}");
        assert!(err.message.contains(key), "{}", err.message);
        assert!(err.message.contains("kaya.promotion"), "{}", err.message);
    }
    Ok(())
}

#[test]
fn promotion_records_may_carry_interpretation_fields() -> Result<(), Box<dyn std::error::Error>> {
    let line = concat!(
        "{\"id\":\"conclusion-1\",\"schema\":\"kaya.event/v0\",",
        "\"type\":\"promotion.conclusion.established\",",
        "\"timestamp\":\"2026-11-16T10:00:00Z\",",
        "\"actor\":{\"type\":\"human\",\"name\":\"alice\"},",
        "\"subject\":{\"type\":\"conclusion\",\"id\":\"assertion-1\"},",
        "\"data\":{\"assertion\":\"assertion-1\",\"conclusion\":\"H-001 partially supported\",\"approver\":\"alice\"},",
        "\"provenance\":{\"tool\":\"kaya\",\"version\":\"0.1.0\",\"reference\":\"assertion-1\"},",
        "\"artifacts\":[]}\n"
    );
    let event = parse_line(line)?;
    assert_eq!(event.r#type, "promotion.conclusion.established");
    assert_eq!(
        event.data["conclusion"],
        serde_json::json!("H-001 partially supported")
    );
    Ok(())
}

#[test]
fn non_object_data_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    for bad in ["[]", "\"observations\"", "3", "null", "true"] {
        let Err(err) = parse_line(&record_with(bad)) else {
            panic!("data {bad} refused");
        };
        assert_eq!(err.label, "kaya.event.data_object", "data {bad}");
        assert!(err.message.contains("data"), "{}", err.message);
    }
    Ok(())
}

#[test]
fn non_string_artifacts_are_refused() -> Result<(), Box<dyn std::error::Error>> {
    let Err(err) = parse_line(&edited(|record| {
        record.insert("artifacts".to_owned(), json!(["reports/run.json", 7]));
    })) else {
        panic!("non-string artifact is refused");
    };
    assert_eq!(err.label, "kaya.event.artifacts_strings");
    assert!(err.message.contains("artifacts[1]"), "{}", err.message);
    Ok(())
}

#[test]
fn empty_actor_subject_and_provenance_parts_are_refused() -> Result<(), Box<dyn std::error::Error>>
{
    let cases: [(&str, &str, &str, &str); 3] = [
        ("actor", "name", "kaya.event.actor_present", "actor.name"),
        ("subject", "id", "kaya.event.subject_present", "subject.id"),
        (
            "provenance",
            "reference",
            "kaya.event.provenance_present",
            "provenance.reference",
        ),
    ];
    for (owner, field, label, named) in cases {
        let Err(err) = parse_line(&edited(|record| {
            let nested = record
                .get_mut(owner)
                .and_then(Value::as_object_mut)
                .unwrap_or_else(|| panic!("fixture nested object"));
            nested.insert(field.to_owned(), json!(""));
        })) else {
            panic!("empty {owner}.{field} should be refused");
        };
        assert_eq!(err.label, label, "empty {owner}.{field}");
        assert!(err.message.contains(named), "{}", err.message);
    }
    Ok(())
}

#[test]
fn actor_kind_serializes_lowercase() -> Result<(), Box<dyn std::error::Error>> {
    let event = parse_line(&record())?;
    let line = to_line(&event)?;
    assert!(
        line.contains(r#""actor":{"type":"tool","name":"cargo-test"}"#),
        "{line}"
    );
    assert!(line.ends_with('\n'));
    assert!(!line.contains("Tool"));
    assert_eq!(ActorType::Human.as_str(), "human");

    let explicit = Event {
        id: "01JAV3Z0Y6W4Z5X8B7C6D5E4F9".to_owned(),
        schema: SCHEMA_V0.to_owned(),
        r#type: "model.entity.created".to_owned(),
        timestamp: "2026-11-16T10:00:00Z".to_owned(),
        actor: Actor {
            r#type: ActorType::Agent,
            name: "agent-1".to_owned(),
        },
        subject: Subject {
            r#type: "Model".to_owned(),
            id: "kaya/Model/MODEL-001".to_owned(),
        },
        data: json!({"entities": 2}),
        provenance: Provenance {
            tool: "kaya".to_owned(),
            version: "0.1.0".to_owned(),
            reference: "session:abc".to_owned(),
        },
        artifacts: Vec::new(),
    };
    let round_tripped = parse_line(&to_line(&explicit)?)?;
    assert_eq!(round_tripped, explicit);
    assert_eq!(round_tripped.actor.r#type, ActorType::Agent);
    Ok(())
}

#[test]
fn new_ids_are_distinct_ulids() -> Result<(), Box<dyn std::error::Error>> {
    let first = new_id();
    let second = new_id();
    assert_eq!(first.len(), 26, "{first}");
    assert_eq!(second.len(), 26, "{second}");
    assert_ne!(first, second);
    // Crockford base32: uppercase alphanumerics minus I, L, O, U.
    assert!(
        first
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()),
        "{first}"
    );
    assert!(!first.chars().any(|c| "ILOU".contains(c)), "{first}");
    Ok(())
}

#[test]
fn duplicate_top_level_key_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let line = record().replacen(
        "\"type\":\"experiment.run.completed\"",
        "\"type\":\"experiment.run.completed\",\"type\":\"experiment.run.completed\"",
        1,
    );
    let Err(err) = parse_line(&line) else {
        panic!("duplicate top-level key is refused");
    };
    assert_eq!(err.label, "kaya.event.duplicate_key");
    assert!(
        err.message.contains("\"type\""),
        "message names the offending key: {}",
        err.message
    );
    Ok(())
}

#[test]
fn duplicate_nested_data_keys_are_refused_naming_the_path() -> Result<(), Box<dyn std::error::Error>>
{
    let cases: [(&str, &str, &str, &str, &str); 3] = [
        (
            "duplicate data key",
            r#"{"passed":3,"passed":4}"#,
            "\"passed\"",
            "data",
            "object path",
        ),
        (
            "escaped spelled duplicate key",
            r#"{"pa\u0073sed":3,"passed":4}"#,
            "\"passed\"",
            "data",
            "object path",
        ),
        (
            "duplicate key in array element",
            r#"{"items":[{"same":1,"same":2}]}"#,
            "\"same\"",
            "data.items[0]",
            "array index",
        ),
    ];
    for (name, data, key, path, path_label) in cases {
        let Err(err) = parse_line(&record_with(data)) else {
            panic!("{name} is refused");
        };
        assert_eq!(
            err.label, "kaya.event.duplicate_key",
            "{name} carries its label"
        );
        assert!(
            err.message.contains(key),
            "message names the offending key: {}",
            err.message
        );
        assert!(
            err.message.contains(path),
            "message names the {path_label}: {}",
            err.message
        );
    }
    Ok(())
}

#[test]
fn duplicate_key_deep_in_data_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let line = record_with(r#"{"nested":{"same":1,"same":2}}"#);
    let Err(err) = parse_line(&line) else {
        panic!("duplicate key at depth is refused");
    };
    assert_eq!(err.label, "kaya.event.duplicate_key");
    assert!(
        err.message.contains("\"same\"") && err.message.contains("data.nested"),
        "message names key and path: {}",
        err.message
    );
    Ok(())
}

#[test]
fn escaped_key_lookalike_is_not_a_duplicate() -> Result<(), Box<dyn std::error::Error>> {
    // The JSON text "a\n" is the key "a" followed by a newline, not "a".
    let line = record_with(r#"{"a":"one","a\n":"two"}"#);
    let event = parse_line(&line)?;
    assert_eq!(
        event.data.get("a"),
        Some(&json!("one")),
        "the plain key keeps its own value"
    );
    assert_eq!(
        event.data.get("a\n"),
        Some(&json!("two")),
        "the newline-suffixed key is distinct, not a duplicate"
    );
    Ok(())
}

#[test]
fn non_finite_floats_cannot_reach_a_write() -> Result<(), Box<dyn std::error::Error>> {
    // serde_json's `Value` cannot carry NaN or an infinity: `Number::from_f64`
    // refuses them, `json!` collapses them to null before any write can see
    // them, and the nearest JSON text spelling is refused at parse. The
    // write-side `kaya.event.non_finite` guard in `to_line` covers the day a
    // non-finite number becomes representable (e.g. the arbitrary_precision
    // feature); today the parse side holds the boundary.
    assert_eq!(serde_json::Number::from_f64(f64::NAN), None);
    let line = record_with(r#"{"ratio": 1e999}"#);
    let Err(err) = parse_line(&line) else {
        panic!("overflowing float literal is refused");
    };
    assert_eq!(err.label, "kaya.event.json");
    Ok(())
}

#[test]
fn finite_float_data_round_trips_stably() -> Result<(), Box<dyn std::error::Error>> {
    let line = record_with(r#"{"big":1e300,"ratio":0.3333333333333333}"#);
    let event = parse_line(&line)?;
    let canonical = to_line(&event)?;
    // serde_json's shortest round-trip (ryu) representation is unchanged
    // by a parse/serialize cycle.
    assert!(
        canonical.contains(r#""ratio":0.3333333333333333"#)
            && canonical.contains(r#""big":1e+300"#),
        "finite floats keep their shortest representation: {canonical}"
    );
    let again = to_line(&parse_line(&canonical)?)?;
    assert_eq!(again, canonical, "serialization is idempotent");
    Ok(())
}
