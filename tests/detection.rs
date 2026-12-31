use global_logistics_rust::{detect_domestic, detect_global, Detection, MatchStatus::*};

fn codes(result: &Detection) -> Vec<&'static str> {
    result.candidates.iter().map(|c| c.code).collect()
}

#[test]
fn normalized_prefix_is_safe_to_suggest() {
    let sf = detect_domestic("  sf1234567890\n");
    assert_eq!(sf, detect_global("SF1234567890"));
    assert_eq!(sf.status, Exact);
    assert!(sf.can_auto_fill());
    assert_eq!(sf.best_match().unwrap().name, "顺丰速运");
    assert_eq!(codes(&detect_global("jd00ab1234")), ["jd"]);
    assert!(detect_global("1Z9999999999999999").can_auto_fill());
}

#[test]
fn length_changes_the_service_and_scope() {
    for prefix in ["SF", "YT"] {
        assert_eq!(detect_global(&format!("{prefix}123456789")).status, Unknown);
        for digits in 10..=12 {
            let number = format!("{prefix}{}", "0".repeat(digits));
            assert!(detect_domestic(&number).can_auto_fill());
        }
        let long = format!("{prefix}1234567890123");
        assert_eq!(detect_domestic(&long).status, Unknown);
        let code = if prefix == "SF" {
            "sf-international"
        } else {
            "yunexpress"
        };
        assert_eq!(codes(&detect_global(&long)), [code]);
    }
    assert_eq!(detect_global("SF12345678901234").status, Unknown);
}

#[test]
fn numbers_and_generic_formats_always_require_confirmation() {
    for (input, code) in [
        ("0012345678901", "zto"),
        ("9400111899223197448523", "usps"),
        ("AB123456789ZZ", "fedex"),
        ("K12345678901", "cre"),
    ] {
        let result = detect_global(input);
        assert_eq!(codes(&result), [code]);
        assert_eq!(result.status, Possible);
        assert!(!result.can_auto_fill());
    }
    for prefix in 0..100 {
        let result = detect_global(&format!("{prefix:02}00000000"));
        if prefix == 77 {
            assert_eq!(result.status, Unknown);
        } else {
            assert_eq!(codes(&result), ["dhl"]);
            assert_eq!(result.status, Possible);
        }
    }
}

#[test]
fn multiple_matches_preserve_priority() {
    let sto = detect_domestic("7730012345678");
    assert_eq!(codes(&sto), ["sto", "zto"]);
    assert_eq!(sto.status, Ambiguous);
    assert!(!sto.can_auto_fill());
    let freight = "320123456789";
    assert_eq!(
        codes(&detect_global(freight)),
        ["zto-freight", "purolator", "uc"]
    );
    assert_eq!(codes(&detect_domestic(freight)), ["zto-freight", "uc"]);
    assert_eq!(detect_domestic(freight).status, Ambiguous);
}

#[test]
fn domestic_filter_does_not_promote_conflicting_matches() {
    for (input, global, local) in [
        ("EA123456789CN", ["ems", "fedex"], "ems"),
        ("JD0001234567890123", ["yodel", "jd"], "jd"),
        ("330112345678", ["purolator", "uc"], "uc"),
    ] {
        let all = detect_global(input);
        assert_eq!(codes(&all), global);
        assert_eq!(all.status, Ambiguous);
        let domestic = detect_domestic(input);
        assert_eq!(codes(&domestic), [local]);
        assert_eq!(domestic.status, Possible);
        assert!(!domestic.can_auto_fill());
    }
}

#[test]
fn reject_invalid_input_without_extracting_substrings() {
    for input in [
        "",
        "\t ",
        "SF１２３４５６７８９０",
        "SF12345 67890",
        "单号：SF1234567890",
        "SF1234567890!",
        "JDabc_0000",
    ] {
        let result = detect_global(input);
        assert_eq!(result.status, Unknown, "{input}");
        assert_eq!(result.best_match(), None);
        assert!(!result.can_auto_fill());
    }
}
