use std::env;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(rquickjs_memory_sanitizer)");
    println!("cargo:rustc-check-cfg=cfg(rquickjs_sanitizer)");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_SANITIZE");
    println!("cargo:rerun-if-env-changed=RUSTFLAGS");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    let memory_sanitizer = env::var("CARGO_CFG_SANITIZE")
        .is_ok_and(|value| value.split(',').any(|value| value == "memory"))
        || env::var("RUSTFLAGS").is_ok_and(|value| value.contains("sanitizer=memory"))
        || env::var("CARGO_ENCODED_RUSTFLAGS")
            .is_ok_and(|value| value.contains("sanitizer=memory"));
    if memory_sanitizer {
        println!("cargo:rustc-cfg=rquickjs_memory_sanitizer");
    }
    let any_sanitizer = env::var("CARGO_CFG_SANITIZE").is_ok_and(|value| !value.is_empty())
        || env::var("RUSTFLAGS").is_ok_and(|value| value.contains("sanitizer="))
        || env::var("CARGO_ENCODED_RUSTFLAGS").is_ok_and(|value| value.contains("sanitizer="));
    if any_sanitizer {
        println!("cargo:rustc-cfg=rquickjs_sanitizer");
    }
}
