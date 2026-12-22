//! Check the public feature surface without workspace feature unification.
use std::{path::Path, process::Command};

#[test]
fn public_profiles() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (features, expected) in [
        ("stock", [false, false, false, true]),
        ("math", [true, false, false, false]),
        ("layout", [true, true, false, false]),
        ("drawing", [true, true, true, false]),
        ("stock,drawing", [true, true, true, true]),
    ] {
        let output = Command::new("cargo")
            .current_dir(&root)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .args([
                "tree",
                "--manifest-path",
                "specs/008-bevy-sdf-ui/verification/features/Cargo.toml",
                "-e",
                "normal",
                "--prefix",
                "none",
                "--features",
                features,
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{features} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let tree = String::from_utf8(output.stdout).unwrap();
        let actual = [
            "bevy_sdf",
            "bevy_sdf_ui",
            "bevy_sdf_ui_render",
            "bevy_ui_render",
        ]
        .map(|name| {
            tree.lines()
                .any(|line| line.split_whitespace().next() == Some(name))
        });
        assert_eq!(actual, expected, "{features}");
    }
}
