//! Validate both example entry points and exclusive file creation.
#[path = "../../../examples/shared/sdf_ui/args.rs"]
mod args;
use args::*;
#[test]
fn validate_modes() {
    let parse = |s: &str, show| {
        Request::parse(
            &s.split_whitespace().map(str::to_owned).collect::<Vec<_>>(),
            show,
        )
    };
    assert!(parse("", false).is_ok());
    for bad in [
        "--bench-v1 match-07 --size 1920x1080 --repeat 1 --report /tmp/excluded.json",
        "--bench-v1 match-01 --size 1920x1080 --repeat 4 --report /tmp/invalid.json",
        "--count 0",
        "--count +2",
        "--count -1",
        "--count 4 --repeat 2",
        "--capture-v1 diag-no --size 600x400 --frame 1",
        "--capture-v1 100-spread50-static --size 600x400 --frame 1",
    ] {
        assert!(parse(bad, false).is_err());
    }
    assert!(parse("--count 123", false).is_ok());
    assert!(parse("--count 2", true).is_err());
    for name in [
        "diag-sparse",
        "diag-dense",
        "diag-lines",
        "diag-panels",
        "diag-zoom",
        "100000-dense50-animated",
        "match-10",
    ] {
        let s = format!("--capture-v1 {name} --size 1920x1080 --frame 0");
        assert!(parse(&s, false).is_ok());
        assert!(parse(&s, true).is_err());
    }
    assert!(parse("--capture-v1 radius --size 1920x1080 --frame 1", true).is_ok());
}
#[test]
fn reset_cancel_and_protect_evidence() {
    let mut input = Controls::new(37);
    input.phase = 3.21;
    input.reset();
    assert_eq!(input.phase, 0.);
    assert_eq!(input.count, 37);
    input.cancel();
    assert!(input.cancelled);
    let path = std::env::temp_dir().join(format!("sdf-existing-{}", std::process::id()));
    write_new(&path, b"first").unwrap();
    assert!(write_new(&path, b"second").is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"first");
    std::fs::remove_file(path).unwrap();
}
#[test]
fn routes_preserve_identity() {
    let parse = |s: &str| {
        Request::parse(
            &s.split_whitespace().map(str::to_owned).collect::<Vec<_>>(),
            false,
        )
        .unwrap()
    };
    assert!(matches!(parse("--count 23"), Request::Interactive(23)));
    assert!(matches!(
        parse("--capture-v1 match-01 --size 1920x1080 --frame 150"),
        Request::Capture {
            case: Case::Matched(1),
            frame: 150,
            size: [1920, 1080]
        }
    ));
    let dir = std::env::temp_dir();
    let dest = dir.join(format!("untimed-{}.json", std::process::id()));
    let Request::Verify { case, size, path } = parse(&format!(
        "--verify-v1 100000-dense50-animated --size native --report {}",
        dest.display()
    )) else {
        panic!()
    };
    assert_eq!(
        case,
        Case::Stress {
            count: 100000,
            distribution: 2,
            animated: true
        }
    );
    assert_eq!(size, None);
    assert_eq!(path, dest);
    let Request::Bench(b) = parse(&format!(
        "--bench-v1 match-01 --size 1920x1080 --repeat 3 --report {}",
        dest.display()
    )) else {
        panic!()
    };
    assert_eq!(
        (b.id, b.case, b.size, b.repeat, b.path),
        ("match-01".into(), Case::Matched(1), [1920, 1080], 3, dest)
    );
}
#[test]
fn variant_keeps_scene_and_phase() {
    let mut argv: Vec<_> = "--capture-v1 scroll --size 1920x1080 --frame 150"
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let original = argv.clone();
    assert_eq!(selection(&argv).unwrap().1, "untuned");
    argv.extend(["--variant".into(), "o02-grid".into()]);
    assert_eq!(selection(&argv).unwrap(), (original.as_slice(), "o02-grid"));
    argv.extend(["--variant".into(), "o02-tree".into()]);
    assert!(selection(&argv).is_err());
}
#[test]
fn development_screen_is_fixed_and_cannot_request_repeats() {
    let args: Vec<_> =
        "--screen-v1 scroll --report /private/tmp/sdf-screen-new.json --variant o04-64"
            .split_whitespace()
            .map(str::to_owned)
            .collect();
    let (a, mode) = selection(&args).unwrap();
    assert_eq!(mode, "o04-64");
    let Request::Bench(b) = Request::parse(a, true).unwrap() else {
        panic!()
    };
    assert_eq!(b.size, [1920, 1080]);
    assert!(b.screen);
    let mut invalid = a.to_vec();
    invalid.extend(["--repeat".into(), "2".into()]);
    assert!(Request::parse(&invalid, true).is_err());
}

#[test]
fn reuse_is_a_development_only_showcase_script() {
    let args: Vec<_> = "--screen-v1 reuse --report /private/tmp/sdf-reuse-args.json"
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let Request::Bench(b) = Request::parse(&args, true).unwrap() else {
        panic!()
    };
    assert!(b.screen);
    assert_eq!(b.case, Case::Script("radius".into()));
    assert_eq!(b.id, "reuse");
    assert!(Request::parse(&args, false).is_err());
    assert!(Case::parse("reuse", true).is_err());
}

#[test]
fn recolor_is_a_short_showcase_comparison() {
    let args: Vec<_> = "--screen-v1 recolor --report /private/tmp/sdf-recolor-args.json"
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let Request::Bench(b) = Request::parse(&args, true).unwrap() else {
        panic!()
    };
    assert!(b.screen);
    assert_eq!(b.id, "recolor");
    assert_eq!(b.size, [1920, 1080]);
    assert!(Request::parse(&args, false).is_err());
    assert!(Case::parse("recolor", true).is_err());
}

#[test]
fn repetition_dimensions_and_zoom_are_independent() {
    for count in [10, 100, 1000, 10000] {
        for (label, fixed) in [
            ("half", Some(0.5)),
            ("one", Some(1.)),
            ("two", Some(2.)),
            ("animated", None),
        ] {
            let grid = RepeatGrid::parse(&format!("repeat-{count}-{label}")).unwrap();
            assert_eq!(grid.columns * grid.rows, count);
            assert_eq!(grid.fixed, fixed);
        }
    }
    assert!(RepeatGrid::parse("repeat-9-half").is_none());
    assert!(RepeatGrid::parse("repeat-100-full").is_none());
}
