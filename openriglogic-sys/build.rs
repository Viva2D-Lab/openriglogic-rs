use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn find_riglogic_lib_name(dir: &Path) -> Option<String> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(stem) = name
            .strip_prefix("lib")
            .and_then(|s| s.strip_suffix(".a").or_else(|| s.strip_suffix(".so")).or_else(|| s.strip_suffix(".dylib")))
        {
            if stem.starts_with("riglogic4") {
                return Some(stem.to_string());
            }
        }
        if let Some(stem) = name.strip_suffix(".lib") {
            if stem.starts_with("riglogic4") {
                return Some(stem.to_string());
            }
        }
    }
    None
}

fn find_lib_recursive(root: &Path, depth: usize) -> Option<(PathBuf, String)> {
    if let Some(name) = find_riglogic_lib_name(root) {
        return Some((root.to_path_buf(), name));
    }
    if depth == 0 {
        return None;
    }
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(found) = find_lib_recursive(&p, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=csrc/openriglogic_c.h");
    println!("cargo:rerun-if-changed=csrc/openriglogic_c.cpp");
    println!("cargo:rerun-if-env-changed=OPENRIGLOGIC_LIB_DIR");
    println!("cargo:rerun-if-env-changed=OPENRIGLOGIC_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=OPENRIGLOGIC_SOURCE_DIR");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let vendored_src = manifest_dir.join("vendor").join("OpenRigLogic");

    let target = env::var("TARGET").unwrap_or_default();
    let is_msvc = target.contains("msvc");
    let crt_static = env::var("CARGO_CFG_TARGET_FEATURE")
        .unwrap_or_default()
        .split(',')
        .any(|f| f == "crt-static");

    let (lib_dir, lib_name, include_dir) = if let Ok(prebuilt_lib_dir) = env::var("OPENRIGLOGIC_LIB_DIR") {
        let lib_path = PathBuf::from(&prebuilt_lib_dir);
        let (found_dir, found_name) = find_lib_recursive(&lib_path, 4).unwrap_or_else(|| {
            panic!(
                "Could not find riglogic4 library under OPENRIGLOGIC_LIB_DIR={}",
                lib_path.display()
            )
        });
        let inc_path = env::var("OPENRIGLOGIC_INCLUDE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| vendored_src.join("include"));
        (found_dir, found_name, inc_path)
    } else {
        let src_dir = env::var("OPENRIGLOGIC_SOURCE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| vendored_src.clone());

        if !src_dir.join("CMakeLists.txt").exists() {
            panic!(
                "OpenRigLogic CMakeLists.txt not found at {}. Set OPENRIGLOGIC_SOURCE_DIR or OPENRIGLOGIC_LIB_DIR.",
                src_dir.display()
            );
        }

        let mut cfg = cmake::Config::new(&src_dir);
        cfg.define("RL_LIBRARY_TYPE", "STATIC")
            .define("RL_BUILD_TESTS", "OFF")
            .define("RL_BUILD_BENCHMARKS", "OFF")
            .define("RL_BUILD_EXAMPLES", "OFF")
            .define("RL_BUILD_TOOLS", "OFF")
            .define("RL_BUILD_FUZZER", "OFF")
            .define("READ_ONLY_SOURCE_TREE", "ON")
            .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
            .build_target("riglogic4");

        if is_msvc {
            // Rust always links the release CRT (/MD or /MT) even in `cargo test` (debug profile),
            // so building the C++ static library in Release avoids MSVC LNK2038 /MDd vs /MD mismatches.
            cfg.profile("Release")
                .define(
                    "CMAKE_MSVC_RUNTIME_LIBRARY",
                    if crt_static {
                        "MultiThreaded"
                    } else {
                        "MultiThreadedDLL"
                    },
                )
                .cxxflag("/DDNA_BUILD_WITH_JSON_SUPPORT");
        } else {
            cfg.cxxflag("-DDNA_BUILD_WITH_JSON_SUPPORT");
        }

        if env::var_os("CARGO_FEATURE_SSE").is_some() {
            cfg.define("RL_BUILD_WITH_SSE", "ON");
        }
        if env::var_os("CARGO_FEATURE_AVX").is_some() {
            cfg.define("RL_BUILD_WITH_AVX", "ON");
        }
        if env::var_os("CARGO_FEATURE_AVX2").is_some() {
            cfg.define("RL_BUILD_WITH_AVX2", "ON");
        }
        if env::var_os("CARGO_FEATURE_AVX512F").is_some() {
            cfg.define("RL_BUILD_WITH_AVX512F", "ON");
        }
        if env::var_os("CARGO_FEATURE_FMA").is_some() {
            cfg.define("RL_BUILD_WITH_FMA", "ON");
        }
        if env::var_os("CARGO_FEATURE_NEON").is_some() {
            cfg.define("RL_BUILD_WITH_NEON", "ON");
        }
        if env::var_os("CARGO_FEATURE_HALF_FLOATS").is_some() {
            cfg.define("RL_BUILD_WITH_HALF_FLOATS", "ON");
        }

        let dst = cfg.build();
        let (found_dir, found_name) = find_lib_recursive(&dst, 4).unwrap_or_else(|| {
            panic!(
                "CMake built OpenRigLogic into {}, but no riglogic4 static library was found.",
                dst.display()
            )
        });
        (found_dir, found_name, src_dir.join("include"))
    };

    // Compile our thin C ABI bridge against OpenRigLogic headers
    let mut bridge = cc::Build::new();
    bridge
        .cpp(true)
        .file("csrc/openriglogic_c.cpp")
        .include("csrc")
        .include(&include_dir)
        .define("DNA_BUILD_WITH_JSON_SUPPORT", None)
        .warnings(false);
    if !is_msvc {
        bridge.flag_if_supported("-std=c++17");
    } else {
        bridge
            .flag("/std:c++17")
            .flag("/EHsc")
            .define("NOMINMAX", None)
            .define("WIN32_LEAN_AND_MEAN", None)
            .static_crt(crt_static);
    }
    bridge.compile("openriglogic_c");

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static={lib_name}");
}
