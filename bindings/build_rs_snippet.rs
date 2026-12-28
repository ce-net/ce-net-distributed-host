//! Drop-in `build.rs` snippet for linking `ce-net-distributed-host` (`libce_net_distributed_host.a`)
//! into any Rust `ce-net` cell or relay.
//!
//! Supports either:
//! 1. Prebuilt `CE_NET_DISTRIBUTED_HOST_LIB_DIR` (ideal for CI / Linux offload builds with `BLOOD_CPU=generic`), or
//! 2. Automatic local rebuild via `blood build ce_net_distributed_host --release --opt 3 --emit staticlib`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if let Ok(prebuilt_dir) = env::var("CE_NET_DISTRIBUTED_HOST_LIB_DIR") {
        println!("cargo:rustc-link-search=native={prebuilt_dir}");
        println!("cargo:rustc-link-lib=static=ce_net_distributed_host");
        println!("cargo:rerun-if-env-changed=CE_NET_DISTRIBUTED_HOST_LIB_DIR");
        return;
    }

    let core_dir = env::var("CE_NET_DISTRIBUTED_HOST_SRC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("../ce-net-distributed-host"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out_lib = out_dir.join("libce_net_distributed_host.a");

    let mut cmd = Command::new(env::var("BLOOD_BIN").unwrap_or_else(|_| "blood".into()));
    cmd.current_dir(&core_dir)
        .args([
            "build",
            "ce_net_distributed_host",
            "--release",
            "--opt",
            "3",
            "--emit",
            "staticlib",
            "-o",
        ])
        .arg(&out_lib);

    if let Ok(target) = env::var("BLOOD_TARGET") {
        cmd.args(["--target", &target]);
    }
    let status = cmd.status().expect("failed to invoke `blood` compiler");
    assert!(status.success(), "blood staticlib build failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=ce_net_distributed_host");
    println!("cargo:rerun-if-env-changed=CE_NET_DISTRIBUTED_HOST_LIB_DIR");
    println!("cargo:rerun-if-env-changed=CE_NET_DISTRIBUTED_HOST_SRC_DIR");
    println!("cargo:rerun-if-env-changed=BLOOD_BIN");
    println!("cargo:rerun-if-env-changed=BLOOD_TARGET");
    for file in [
        "package.blood",
        "src/naming.blood",
        "src/resolve.blood",
        "src/ffi.blood",
    ] {
        println!("cargo:rerun-if-changed={}", core_dir.join(file).display());
    }
}
