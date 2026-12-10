use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=swift-bridge");
    println!("cargo:rerun-if-env-changed=DOCS_RS");
    println!("cargo:rerun-if-env-changed=IPHONEOS_DEPLOYMENT_TARGET");
    println!("cargo:rerun-if-env-changed=SDKROOT");
    println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");

    if env::var("DOCS_RS").is_ok() {
        return;
    }

    println!("cargo:rustc-link-lib=framework=QuartzCore");
    println!("cargo:rustc-link-lib=framework=Metal");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    println!("cargo:rustc-link-lib=framework=CoreVideo");
    println!("cargo:rustc-link-lib=framework=CoreImage");
    println!("cargo:rustc-link-lib=framework=Foundation");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-lib=framework=AppKit");
    }

    let swift_dir = "swift-bridge";
    let out_dir = env::var("OUT_DIR").expect("missing OUT_DIR");
    let swift_build_dir = format!("{out_dir}/swift-build");

    let (swift_triple, sdk_path) = swift_target("coreanimation-rs");

    let swift_args = [
        "build",
        "-c",
        "release",
        "--triple",
        &swift_triple,
        "--package-path",
        swift_dir,
        "--scratch-path",
        &swift_build_dir,
    ];

    let mut swift_build = Command::new("swift");
    swift_build.args(swift_args).args(["--jobs", "4"]);
    if let Some(sdk) = &sdk_path {
        swift_build.args(["--sdk", sdk]);
    }
    let output = swift_build.output().expect("failed to build Swift bridge");

    assert!(
        output.status.success(),
        "Swift build failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let output = swift_build
        .arg("--show-bin-path")
        .output()
        .expect("failed to query the Swift product path");
    assert!(
        output.status.success(),
        "Swift product path query failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let swift_bin_dir = String::from_utf8(output.stdout).expect("Swift product path must be UTF-8");
    let swift_bin_dir = swift_bin_dir.trim();
    assert!(!swift_bin_dir.is_empty(), "Swift product path is empty");

    println!("cargo:rustc-link-search=native={swift_bin_dir}");
    println!("cargo:rustc-link-lib=static=CoreAnimationBridge");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    if let Ok(output) = Command::new("xcode-select").arg("-p").output() {
        if output.status.success() {
            let xcode_path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            let swift_lib_path =
                format!("{xcode_path}/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx");
            println!("cargo:rustc-link-search=native={swift_lib_path}");
        }
    }
}

fn swift_target(crate_name: &str) -> (String, Option<String>) {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_abi = env::var("CARGO_CFG_TARGET_ABI").unwrap_or_default();
    assert_ne!(target_abi, "macabi", "Mac Catalyst is not supported");
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let arch = match target_arch.as_str() {
        "x86_64" => "x86_64",
        "aarch64" => "arm64",
        other => panic!("{crate_name}: unsupported target arch '{other}'. Expected x86_64 or aarch64."),
    };
    let (triple, sdk) = match (target_os.as_str(), target_abi.as_str()) {
        ("ios", "sim") => (
            format!("{arch}-apple-ios{}-simulator", ios_deployment_target()),
            Some("iphonesimulator"),
        ),
        ("ios", _) => (format!("{arch}-apple-ios{}", ios_deployment_target()), Some("iphoneos")),
        _ => (format!("{arch}-apple-macosx"), None),
    };
    let sdk_path = sdk.map(|sdk| {
        let output = Command::new("xcrun")
            .args(["--sdk", sdk, "--show-sdk-path"])
            .output()
            .expect("failed to run xcrun");
        assert!(output.status.success(), "xcrun could not find the {sdk} SDK");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    });
    (triple, sdk_path)
}

fn ios_deployment_target() -> String {
    env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "26.0".into())
}
