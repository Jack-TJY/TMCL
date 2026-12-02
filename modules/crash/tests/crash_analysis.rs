use std::collections::HashSet;
use std::path::PathBuf;

use tmcl_common::ErrorCode;
use tmcl_crash::*;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/crash")
}

fn param<'a>(res: &'a CrashAnalysis, key: &str) -> Option<&'a str> {
    res.diagnoses[0].params.get(key).map(String::as_str)
}

#[test]
fn every_builtin_rule_is_covered_by_crash_fixtures() {
    RuleEngine::load_builtin().expect("builtin JSON rules must be valid");
    let (rules, mut hit_rules, mut count) = (builtin_rules(), HashSet::new(), 0);
    assert_eq!(rules.len(), 17);
    for entry in std::fs::read_dir(fixtures_dir()).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        count += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        let is_log = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("log_"));
        let res = if is_log {
            analyze_text(None, Some(&text))
        } else {
            analyze_text(Some(&text), None)
        };
        assert!(!res.diagnoses.is_empty(), "unmatched: {}", path.display());
        hit_rules.extend(res.diagnoses.into_iter().map(|d| d.rule_id));
    }
    assert_eq!(count, 17);
    let missing: Vec<_> = rules
        .iter()
        .map(|r| &r.id)
        .filter(|id| !hit_rules.contains(*id))
        .collect();
    assert!(missing.is_empty(), "missing fixture for rules: {missing:?}");
}

#[test]
fn extracts_structured_params_and_summary_across_domains() {
    assert_eq!(
        [52, 61, 65, 40].map(class_major_to_java),
        [Some(8), Some(17), Some(21), None]
    );
    let read = |n: &str| std::fs::read_to_string(fixtures_dir().join(n)).unwrap();

    let java_res = analyze_text(None, Some(&read("log_java_unsupported_class_version.txt")));
    assert_eq!(java_res.diagnoses[0].category, CrashCategory::JavaVersion);
    assert_eq!(
        (
            param(&java_res, "required_java"),
            param(&java_res, "current_java")
        ),
        (Some("21"), Some("17"))
    );
    assert_eq!(
        java_res.summary.minecraft_version.as_deref(),
        Some("1.20.5")
    );

    let oom = analyze_text(Some(&read("memory_heap_space.txt")), None);
    assert_eq!(
        (&*oom.diagnoses[0].rule_id, param(&oom, "max_heap")),
        ("memory.heap_space", Some("2048M"))
    );
    assert_eq!(
        oom.summary.java_version.as_deref(),
        Some("17.0.8, Microsoft")
    );
    assert!(oom.summary.mods.iter().any(|m| m.starts_with("sodium:")));

    let dep = analyze_text(Some(&read("dep_forge_missing.txt")), None);
    assert_eq!(
        (param(&dep, "dependency"), param(&dep, "mod")),
        (Some("geckolib"), Some("examplemod"))
    );

    assert_eq!(
        param(
            &analyze_text(
                None,
                Some(&read("log_graphics_driver_access_violation.txt"))
            ),
            "gpu_vendor"
        ),
        Some("amd")
    );
    assert_eq!(
        param(
            &analyze_text(None, Some("EXCEPTION_ACCESS_VIOLATION [nvoglv64.dll+0x10]")),
            "gpu_vendor"
        ),
        Some("nvidia")
    );
    assert_eq!(
        param(
            &analyze_text(None, Some("EXCEPTION_ACCESS_VIOLATION [ig7icd64.dll+0x20]")),
            "gpu_vendor"
        ),
        Some("intel")
    );
}

#[test]
fn game_dir_deduplicates_redacts_and_bounds_large_files() {
    let tmp = tempfile::tempdir().unwrap();
    let (game, reports, logs) = (
        tmp.path(),
        tmp.path().join("crash-reports"),
        tmp.path().join("logs"),
    );
    assert!(analyze_game_dir(game).unwrap().diagnoses.is_empty());
    std::fs::create_dir_all(&reports).unwrap();
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(
        reports.join("crash-2026-10-20_10.00.00-client.txt"),
        "java.lang.OutOfMemoryError: Metaspace",
    )
    .unwrap();
    std::fs::write(
        reports.join("crash-2026-10-22_12.00.00-client.txt"),
        "Time: 2026-10-22 12:00:00\nDescription: C:\\Users\\Alice\\mc --accessToken tok1 --uuid 069a79f4-44e9-4726-a5be-fca90e38aaf5\njava.lang.OutOfMemoryError: Java heap space\n",
    ).unwrap();
    std::fs::write(
        logs.join("latest.log"),
        "-Xmx4096M token:jwt_val a@b.com\njava.lang.OutOfMemoryError: Java heap space\n",
    )
    .unwrap();

    let res = analyze_game_dir(game).unwrap();
    assert_eq!(
        (
            res.crash_report_file.as_deref(),
            res.diagnoses.len(),
            param(&res, "max_heap")
        ),
        (
            Some("crash-2026-10-22_12.00.00-client.txt"),
            1,
            Some("4096M")
        )
    );
    let desc = res.summary.description.unwrap();
    assert!(!desc.contains("Alice") && !desc.contains("tok1") && !desc.contains("069a79f4"));

    let big = game.join("huge.log");
    std::fs::write(
        &big,
        format!("HEAD_LINE\n{}TAIL_LINE\n", "pad_1234567890\n".repeat(200)),
    )
    .unwrap();
    let bounded = read_bounded_file(&big, 256).unwrap();
    assert!(
        bounded.len() <= 257
            && bounded.starts_with("HEAD_LINE")
            && bounded.ends_with("TAIL_LINE\n")
    );
}

#[test]
fn validates_custom_rules_and_rejects_invalid_schemas_or_patterns() {
    assert_eq!(
        RuleEngine::from_json_str(r#"{"schema": 99, "rules": []}"#)
            .unwrap_err()
            .code,
        ErrorCode::CommonConfigSchemaUnsupported
    );
    for bad in [
        r#"{"schema": 1, "rules": [{"id": "x", "category": "opengl_error", "priority": 1}]}"#,
        r#"{"schema": 1, "rules": [{"id": "x", "category": "opengl_error", "priority": 1, "all": [{"regex": "("}]}]}"#,
    ] {
        assert_eq!(
            RuleEngine::from_json_str(bad).unwrap_err().code,
            ErrorCode::CommonJson
        );
    }
    let mut engine = RuleEngine::load_builtin().unwrap();
    engine.extend_from_json_str(r#"{"schema": 1, "rules": [{"id": "custom.shader", "category": "opengl_error", "priority": 99, "source": "latest_log", "all": [{"contains": "ShaderErr"}], "none": [{"contains": "SKIP"}]}]}"#).unwrap();
    assert!(
        analyze_text_with(&engine, Some("ShaderErr"), None)
            .diagnoses
            .is_empty()
    );
    assert!(
        analyze_text_with(&engine, None, Some("ShaderErr SKIP"))
            .diagnoses
            .is_empty()
    );
    assert_eq!(
        analyze_text_with(&engine, None, Some("ShaderErr x")).diagnoses[0].rule_id,
        "custom.shader"
    );
}
