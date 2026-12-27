use native_engine::replay::InputScript;
use native_runtime::Input;

#[test]
fn compact_controls_preserve_legacy_input_sequence() {
    let script: InputScript = ".lrjLR".parse().unwrap();
    assert_eq!(script.len(), 6);
    assert_eq!(script.input_at(0), Input::default());
    assert!(script.input_at(1).left);
    assert!(script.input_at(2).right);
    assert!(script.input_at(3).jump);
    assert!(script.input_at(4).left && script.input_at(4).jump_held);
    assert!(script.input_at(5).right && script.input_at(5).jump_held);
}

#[test]
fn script_uses_neutral_input_after_the_last_frame() {
    let script: InputScript = "r*4".parse().unwrap();
    assert!(script.input_at(3).right);
    assert_eq!(script.input_at(4), Input::default());
    assert_eq!(script.input_at(usize::MAX), Input::default());
}

#[test]
fn comments_and_windows_line_endings_are_accepted() {
    let script: InputScript = "# opening\r\nR r*3\r\n# pause\r\n. j\r\n".parse().unwrap();
    assert_eq!(script.len(), 6);
    assert!(script.input_at(0).jump);
    assert!(script.input_at(3).right);
    assert_eq!(script.input_at(4), Input::default());
    assert!(script.input_at(5).jump);
}

#[test]
fn repeat_spans_are_equivalent_to_explicit_frames() {
    let packed: InputScript = "l*4 r*3 j . .*2".parse().unwrap();
    let explicit: InputScript = "llllrrrj...".parse().unwrap();
    assert_eq!(packed, explicit);
}

#[test]
fn adjacent_spans_with_the_same_control_are_canonical() {
    let a: InputScript = "r*37 r*8 rr l".parse().unwrap();
    let b: InputScript = "r*47 l".parse().unwrap();
    assert_eq!(a, b);
}

#[test]
fn script_errors_point_to_the_actual_line() {
    let error = "r*5\n# idle\nwhat".parse::<InputScript>().unwrap_err();
    assert_eq!(error.line, 3);
    assert!(error.to_string().contains("line 3"));
}

#[test]
fn rejects_a_zero_repeat() {
    assert!("r*0".parse::<InputScript>().is_err());
}

#[test]
fn rejects_multiple_controls_before_a_repeat() {
    assert!("rL*5".parse::<InputScript>().is_err());
}

#[test]
fn rejects_missing_or_ambiguous_repeat_counts() {
    for bad in ["r*", "r*+2", "r*-2", "r*1*2", "r*١"] {
        assert!(bad.parse::<InputScript>().is_err(), "{bad}");
    }
}

#[test]
fn rejects_non_ascii_controls() {
    assert!("Ｒ".parse::<InputScript>().is_err());
}

#[test]
fn huge_repeat_is_indexable_without_expansion() {
    let script: InputScript = format!("r*{}", usize::MAX).parse().unwrap();
    assert_eq!(script.len(), usize::MAX);
    assert!(script.input_at(usize::MAX - 1).right);
    assert_eq!(script.input_at(usize::MAX), Input::default());
}

#[test]
fn reports_total_tick_count_overflow() {
    let error = format!("r*{}\n.", usize::MAX)
        .parse::<InputScript>()
        .unwrap_err();
    assert_eq!(error.line, 2);
    assert_eq!(error.reason, "script tick count overflows");
}

#[test]
fn empty_or_comment_only_script_is_valid() {
    let script: InputScript = " \n# wait here\n\t".parse().unwrap();
    assert!(script.is_empty());
    assert_eq!(script.input_at(0), Input::default());
}

#[test]
fn inline_comment_stops_parsing_at_hash() {
    let script: InputScript = "r# unused \nL".parse().unwrap();
    assert_eq!(script.len(), 2);
    assert!(script.input_at(0).right);
    assert!(script.input_at(1).left && script.input_at(1).jump);
}
