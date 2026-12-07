// Copyright 2015 The Rust Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution and at
// http://rust-lang.org/COPYRIGHT.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::{
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

include!("src/env.rs");

macro_rules! info {
    ($($args:tt)*) => { println!($($args)*) }
}

macro_rules! warning {
    ($arg:tt, $($args:tt)*) => {
        println!(concat!(concat!("cargo:warning=\"", $arg), "\""), $($args)*)
    }
}

fn read_and_watch_env_impl<T, F>(name: &str, env_getter: F) -> Option<T>
where
    F: Fn(&str) -> Option<T>,
{
    let prefix = env::var("TARGET").unwrap().to_uppercase().replace('-', "_");
    let prefixed_name = format!("{}_{}", prefix, name);

    println!("cargo:rerun-if-env-changed={}", prefixed_name);
    if let Some(value) = env_getter(&prefixed_name) {
        return Some(value);
    }

    println!("cargo:rerun-if-env-changed={}", name);
    env_getter(name)
}

fn read_and_watch_env(name: &str) -> Result<String, env::VarError> {
    read_and_watch_env_impl(name, |n| env::var(n).ok()).ok_or(env::VarError::NotPresent)
}

fn read_and_watch_env_os(name: &str) -> Option<OsString> {
    read_and_watch_env_impl(name, |n| env::var_os(n))
}

fn copy_recursively(src: &Path, dst: &Path) -> io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_dir() {
            // There should be very few layer in the project, use recusion to keep simple.
            copy_recursively(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn expect_env(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{} was not set", name))
}

// TODO: split main functions and remove following allow.
#[allow(clippy::cognitive_complexity)]
fn main() {
    let target = expect_env("TARGET");
    let host = expect_env("HOST");
    let num_jobs = expect_env("NUM_JOBS");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR was not set"));
    let src_dir = env::current_dir().expect("failed to get current directory");
    let version = expect_env("CARGO_PKG_VERSION");
    let je_version = version
        .split_once('+')
        .expect("jemalloc version is missing")
        .1;

    info!("TARGET={}", target);
    info!("HOST={}", host);
    info!("NUM_JOBS={}", num_jobs);
    info!("OUT_DIR={:?}", out_dir);
    let build_dir = out_dir.join("build");
    info!("BUILD_DIR={:?}", build_dir);
    info!("SRC_DIR={:?}", src_dir);

    if UNSUPPORTED_TARGETS.iter().any(|i| target.contains(i)) {
        panic!("jemalloc does not support target: {}", target);
    }

    if UNTESTED_TARGETS.iter().any(|i| target.contains(i)) {
        warning!("jemalloc support for `{}` is untested", target);
    }

    let mut use_prefix =
        env::var("CARGO_FEATURE_UNPREFIXED_MALLOC_ON_SUPPORTED_PLATFORMS").is_err();

    if !use_prefix
        && NO_UNPREFIXED_MALLOC_TARGETS
            .iter()
            .any(|i| target.contains(i))
    {
        // Apple targets don't support unprefixed, but they do support
        // overriding (if you do the `zone_register` trick), so no need to
        // warn there.
        let override_ = env::var("CARGO_FEATURE_OVERRIDE_ALLOCATOR_ON_SUPPORTED_PLATFORMS").is_ok();
        if !target.contains("apple") || !override_ {
            warning!(
                "Unprefixed `malloc` requested on unsupported platform `{}` => using prefixed `malloc`",
                target
            );
        }
        use_prefix = true;
    }

    // this has to occur before the early return when JEMALLOC_OVERRIDE is set
    if use_prefix {
        println!("cargo:rustc-cfg=prefixed");
    }

    let lg_quantum = read_and_watch_env("JEMALLOC_SYS_WITH_LG_QUANTUM")
        .ok()
        .filter(|value| !value.is_empty());
    if let Some(lg_quantum) = &lg_quantum {
        println!("cargo:rustc-env=JEMALLOC_LG_QUANTUM={lg_quantum}");
    }

    if let Some(jemalloc) = read_and_watch_env_os("JEMALLOC_OVERRIDE") {
        info!("jemalloc override set");
        let jemalloc = PathBuf::from(jemalloc);
        assert!(
            jemalloc.exists(),
            "Path to `jemalloc` in `JEMALLOC_OVERRIDE={}` does not exist",
            jemalloc.display()
        );
        configure_c_bool(|| matches!(env::var("CARGO_CFG_TARGET_ENV").as_deref(), Ok("msvc")));
        println!(
            "cargo:rustc-link-search=native={}",
            jemalloc.parent().unwrap().display()
        );
        let stem = jemalloc.file_stem().unwrap().to_str().unwrap();
        let name = jemalloc.file_name().unwrap().to_str().unwrap();
        let kind = if name.ends_with(".a") {
            "static"
        } else {
            "dylib"
        };
        println!("cargo:rustc-link-lib={}={}", kind, &stem[3..]);
        return;
    }
    let debug = cfg!(feature = "debug");
    let mut build = cc::Build::new();
    // Keep the bundled allocator optimized in Cargo's default dev and test profiles.
    if !debug && env::var("OPT_LEVEL").as_deref() == Ok("0") {
        build.opt_level(3);
    }
    // Disable -Wextra warnings - jemalloc doesn't compile free of warnings with
    // it enabled: https://github.com/jemalloc/jemalloc/issues/1196
    let compiler = build.extra_warnings(false).get_compiler();
    let mut cflags = OsString::new();
    if (compiler.is_like_gnu() || compiler.is_like_clang())
        && matches!(env::var("DEBUG").as_deref(), Ok("false" | "0" | "none"))
    {
        // Override configure's -g3, while letting explicit CFLAGS take precedence.
        cflags.push("-g0 ");
    }
    cflags.push(compiler.cflags_env());
    let ldflags = read_and_watch_env("LDFLAGS")
        .map(OsString::from)
        .unwrap_or_default();
    let cppflags = read_and_watch_env("CPPFLAGS")
        .map(OsString::from)
        .unwrap_or_default();

    // Use cc_env() to get the full CC value including any wrapper (e.g. sccache).
    // cc_env() returns empty when no wrapper is configured, so fall back to path().
    let cc = compiler.cc_env();
    let cc = if cc.is_empty() {
        compiler.path().as_os_str().to_owned()
    } else {
        cc
    };

    info!("CC={:?}", cc);
    info!("CFLAGS={:?}", cflags);
    info!("LDFLAGS={:?}", ldflags);
    info!("CPPFLAGS={:?}", cppflags);

    assert!(out_dir.exists(), "OUT_DIR does not exist");
    let jemalloc_repo_dir = PathBuf::from("jemalloc");
    info!("JEMALLOC_REPO_DIR={:?}", jemalloc_repo_dir);

    if build_dir.exists() {
        fs::remove_dir_all(build_dir.clone()).unwrap();
    }
    // Copy jemalloc submodule to the OUT_DIR
    copy_recursively(&jemalloc_repo_dir, &build_dir)
        .expect("failed to copy jemalloc source code to OUT_DIR");
    assert!(build_dir.exists());

    // Configuration files
    let config_files = ["configure"];

    // Copy the configuration files to jemalloc's source directory
    for f in &config_files {
        fs::copy(Path::new("configure").join(f), build_dir.join(f))
            .expect("failed to copy config file to OUT_DIR");
    }

    // Run configure:
    let configure = build_dir.join("configure");
    let mut cmd = Command::new("sh");
    cmd.arg(
        configure
            .to_str()
            .unwrap()
            .replace("C:\\", "/c/")
            .replace('\\', "/"),
    )
    .current_dir(&build_dir)
    .env("CC", &cc)
    .env("CFLAGS", &cflags)
    .env("LDFLAGS", &ldflags)
    .env("CPPFLAGS", &cppflags)
    .arg(format!("--with-version={je_version}"))
    .arg("--disable-cxx")
    .arg("--enable-doc=no")
    .arg("--enable-shared=no");

    if target.contains("ios") {
        // newer iOS deviced have 16kb page sizes:
        // closed: https://github.com/gnzlbg/jemallocator/issues/68
        cmd.arg("--with-lg-page=14");
    }

    // collect `malloc_conf` string:
    let mut malloc_conf = String::new();

    if let Some(bg) = BackgroundThreadSupport::new(&target) {
        // `jemalloc` is compiled with background thread run-time support on
        // available platforms by default so there is nothing to do to enable
        // it.

        if bg.always_enabled {
            // Background thread support does not enable background threads at
            // run-time, just support for enabling them via run-time configuration
            // options (they are disabled by default)

            // The `enable_background_threads` cargo feature forces background
            // threads to be enabled at run-time by default:
            malloc_conf += "background_thread:true";
        }
    } else {
        // Background thread run-time support is disabled by
        // disabling background threads at compile-time:
        malloc_conf += "background_thread:false";
    }

    if let Ok(malloc_conf_opts) = read_and_watch_env("JEMALLOC_SYS_WITH_MALLOC_CONF") {
        if !malloc_conf.is_empty() {
            malloc_conf.push(',');
        }
        malloc_conf.push_str(&malloc_conf_opts);
    }

    if !malloc_conf.is_empty() {
        info!("--with-malloc-conf={}", malloc_conf);
        cmd.arg(format!("--with-malloc-conf={malloc_conf}"));
    }

    if let Ok(lg_page) = read_and_watch_env("JEMALLOC_SYS_WITH_LG_PAGE") {
        info!("--with-lg-page={}", lg_page);
        cmd.arg(format!("--with-lg-page={lg_page}"));
    }

    if let Ok(lg_hugepage) = read_and_watch_env("JEMALLOC_SYS_WITH_LG_HUGEPAGE") {
        info!("--with-lg-hugepage={}", lg_hugepage);
        cmd.arg(format!("--with-lg-hugepage={lg_hugepage}"));
    }

    if let Some(lg_quantum) = &lg_quantum {
        info!("--with-lg-quantum={}", lg_quantum);
        cmd.arg(format!("--with-lg-quantum={lg_quantum}"));
    }

    if let Ok(lg_vaddr) = read_and_watch_env("JEMALLOC_SYS_WITH_LG_VADDR") {
        info!("--with-lg-vaddr={}", lg_vaddr);
        cmd.arg(format!("--with-lg-vaddr={lg_vaddr}"));
    }

    if use_prefix {
        cmd.arg("--with-jemalloc-prefix=_rjem_");
        info!("--with-jemalloc-prefix=_rjem_");
    }

    cmd.arg("--with-private-namespace=_rjem_");

    if debug {
        info!("CARGO_FEATURE_DEBUG set");
        cmd.arg("--enable-debug");
    }

    if env::var("CARGO_FEATURE_PROFILING").is_ok() {
        info!("CARGO_FEATURE_PROFILING set");
        cmd.arg("--enable-prof");
    }

    let profiling_libunwind = env::var("CARGO_FEATURE_PROFILING_LIBUNWIND").is_ok();
    let profiling_frameptr = env::var("CARGO_FEATURE_PROFILING_FRAMEPTR").is_ok();
    // jemalloc picks a single backtrace method at configure time, and libunwind
    // wins over frameptr if both are enabled. We make them mutually exclusive to
    // avoid confusion resulting from configuration priority.
    if profiling_libunwind && profiling_frameptr {
        panic!(
            "features `profiling_libunwind` and `profiling_frameptr` are mutually \
             exclusive; enable only one heap-profiling backtrace method"
        );
    }

    if profiling_libunwind {
        info!("CARGO_FEATURE_PROFILING_LIBUNWIND set");
        cmd.arg("--enable-prof-libunwind");
        // On Apple platforms unwind symbols live in libSystem, and on
        // Windows libunwind is not available. Everywhere else (Linux,
        // FreeBSD, etc.) we need to link it explicitly.
        if !target.contains("apple") && !target.contains("windows") {
            println!("cargo:rustc-link-lib=unwind");
        }
    }

    if profiling_frameptr {
        if !target.contains("linux") {
            panic!("feature `profiling_frameptr` is only supported on Linux targets");
        }
        info!("CARGO_FEATURE_PROFILING_FRAMEPTR set");
        cmd.arg("--enable-prof-frameptr");
    }

    if env::var("CARGO_FEATURE_STATS").is_ok() {
        info!("CARGO_FEATURE_STATS set");
        cmd.arg("--enable-stats");
    } else {
        info!("CARGO_FEATURE_STATS not set");
        cmd.arg("--disable-stats");
    }

    if env::var("CARGO_FEATURE_DISABLE_INITIAL_EXEC_TLS").is_ok() {
        info!("CARGO_FEATURE_DISABLE_INITIAL_EXEC_TLS set");
        cmd.arg("--disable-initial-exec-tls");
    }

    if env::var("CARGO_FEATURE_DISABLE_CACHE_OBLIVIOUS").is_ok() {
        info!("CARGO_FEATURE_DISABLE_CACHE_OBLIVIOUS set");
        cmd.arg("--disable-cache-oblivious");
    }

    cmd.arg(format!("--host={}", gnu_target(&target)));
    cmd.arg(format!("--build={}", gnu_target(&host)));
    // The generated shell and Makefile rules need forward slashes on Windows.
    let prefix = out_dir
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    cmd.arg(format!("--prefix={prefix}"));

    run_and_log(&mut cmd, &build_dir.join("config.log"));

    // The configured compiler flags can override the Rust target's default quantum.
    if lg_quantum.is_none() {
        let makefile = fs::read(build_dir.join("Makefile"))
            .expect("failed to read the configured jemalloc Makefile");
        if makefile_mentions_lg_quantum(&String::from_utf8_lossy(&makefile)) {
            println!("cargo:rustc-env=JEMALLOC_LG_QUANTUM=0");
        }
    }

    // With the legacy C99 headers, cl.exe uses BOOL and clang-cl uses _Bool.
    configure_c_bool(|| {
        compiler.is_like_msvc() && !compiler.is_like_clang_cl() && uses_msvc_compat_bool(&build_dir)
    });

    // Make:
    let make = make_cmd(&host);
    run(&mut make_command(make, &build_dir, &num_jobs));

    // Skip watching this environment variables to avoid rebuild in CI.
    if env::var("JEMALLOC_SYS_RUN_JEMALLOC_TESTS").is_ok() {
        info!("Building and running jemalloc tests...");

        let mut cmd = make_command(make, &build_dir, &num_jobs);

        // Make tests:
        run(cmd.arg("tests"));

        // Run tests:
        run(Command::new(make).current_dir(&build_dir).arg("check"));
    }

    // Make install:
    run(make_command(make, &build_dir, &num_jobs)
        .arg("install_lib_static")
        .arg("install_include"));

    // Try to remove the build directory to avoid it wasting disk space in the target directory
    let _ = fs::remove_dir_all(build_dir);

    println!("cargo:root={}", out_dir.display());

    // Linkage directives to pull in jemalloc and its dependencies.
    //
    // On some platforms we need to be sure to link in `pthread` which jemalloc
    // depends on, and specifically on android we need to also link to libgcc.
    // Currently jemalloc is compiled with gcc which will generate calls to
    // intrinsics that are libgcc specific (e.g. those intrinsics aren't present in
    // libcompiler-rt), so link that in to get that support.
    if target.contains("windows") {
        // MinGW and MSVC both install the static archive as jemalloc_s.lib.
        println!("cargo:rustc-link-lib=static:+verbatim=jemalloc_s.lib");
    } else {
        println!("cargo:rustc-link-lib=static=jemalloc_pic");
    }
    println!("cargo:rustc-link-search=native={}/lib", out_dir.display());
    if target.contains("android") {
        println!("cargo:rustc-link-lib=gcc");
    } else if !target.contains("windows") {
        println!("cargo:rustc-link-arg=-pthread");
    }
    // GCC may generate a __atomic_exchange_1 library call which requires -latomic
    // during the final linking. https://github.com/riscv-collab/riscv-gcc/issues/12
    if target.contains("riscv") {
        println!("cargo:rustc-link-lib=atomic");
        // Base rv64gc has no count-trailing-zeros instruction (that is Zbb), so gcc
        // lowers the ffs in bit_util.h to a __ffsdi2 call. compiler_builtins carries
        // the rest of the *di2 family but not that one, so a -nodefaultlibs link
        // needs libgcc named, as on android above.
        if compiler.is_like_gnu() {
            println!("cargo:rustc-link-lib=gcc");
        }
    }
    println!("cargo:rerun-if-changed=jemalloc");
    println!("cargo:rerun-if-changed=configure/configure");

    if target.contains("android") {
        // These symbols are used by jemalloc on android but the really old android
        // we're building on doesn't have them defined, so just make sure the symbols
        // are available.
        cc::Build::new()
            .file("src/pthread_atfork.c")
            .compile("pthread_atfork");
        println!("cargo:rerun-if-changed=src/pthread_atfork.c");
    }
}

fn makefile_mentions_lg_quantum(makefile: &str) -> bool {
    makefile
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .any(|line| {
            line.match_indices("LG_QUANTUM").any(|(index, name)| {
                let after = &line[index + name.len()..];
                after.is_empty()
                    || after.starts_with(|c: char| {
                        c.is_ascii_whitespace() || matches!(c, '=' | '\'' | '"')
                    })
            })
        })
}

fn uses_msvc_compat_bool(build_dir: &Path) -> bool {
    let makefile = fs::read(build_dir.join("Makefile"))
        .expect("failed to read the configured jemalloc Makefile");
    let configured_cppflags = makefile
        .split(|&byte| byte == b'\n')
        .find_map(|line| line.strip_prefix(b"CPPFLAGS :="))
        .expect("jemalloc Makefile did not report CPPFLAGS");
    configured_cppflags
        .split(u8::is_ascii_whitespace)
        .any(|flag| flag.starts_with(b"-I") && flag.ends_with(b"/include/msvc_compat/C99"))
}

fn configure_c_bool(default_int_bool: impl FnOnce() -> bool) {
    let size = match read_and_watch_env_os("JEMALLOC_SYS_OVERRIDE_BOOL_SIZE") {
        Some(size) if size == "1" => 1,
        Some(size) if size == "4" => 4,
        Some(_) => panic!("JEMALLOC_SYS_OVERRIDE_BOOL_SIZE must be 1 or 4"),
        None => {
            if default_int_bool() {
                4
            } else {
                1
            }
        }
    };
    println!("cargo:rustc-cfg=jemalloc_bool_size=\"{size}\"");
}

fn make_command(make_cmd: &str, build_dir: &Path, num_jobs: &str) -> Command {
    let mut cmd = Command::new(make_cmd);
    cmd.current_dir(build_dir);

    if let Ok(makeflags) = std::env::var("CARGO_MAKEFLAGS") {
        let makeflags = if let Ok(orig_makeflags) = std::env::var("MAKEFLAGS") {
            // Prepend Cargo makeflags before externally configured makeflags
            // Adding Cargo makeflags at the end was causing issues, see
            // https://github.com/tikv/jemallocator/issues/92#issuecomment-3536269176.
            format!("{makeflags} {orig_makeflags}")
        } else {
            makeflags
        };
        cmd.env("MAKEFLAGS", makeflags);
    } else {
        cmd.arg("-j").arg(num_jobs);
    }
    cmd
}

fn run_and_log(cmd: &mut Command, log_file: &Path) {
    execute(cmd, || {
        // In CI systems print the whole log since it can be difficult to get to
        // a log file after the build fails. Otherwise print the last 100 lines
        // to keep the output concise.
        if env::var_os("CI").is_some() {
            run(Command::new("cat").arg(log_file));
        } else {
            run(Command::new("tail").arg("-n").arg("100").arg(log_file));
        }
    })
}

fn run(cmd: &mut Command) {
    execute(cmd, || ());
}

fn execute(cmd: &mut Command, on_fail: impl FnOnce()) {
    println!("running: {cmd:?}");
    let status = match cmd.status() {
        Ok(status) => status,
        Err(e) => panic!("failed to execute command: {}", e),
    };
    if !status.success() {
        on_fail();
        panic!(
            "command did not execute successfully: {:?}\n\
             expected success, got: {}",
            cmd, status
        );
    }
}

fn gnu_target(target: &str) -> String {
    match target {
        "i686-pc-windows-msvc" => "i686-pc-win32".to_string(),
        "x86_64-pc-windows-msvc" => "x86_64-pc-win32".to_string(),
        "i686-pc-windows-gnu" | "i686-pc-windows-gnullvm" => "i686-w64-mingw32".to_string(),
        "x86_64-pc-windows-gnu" | "x86_64-pc-windows-gnullvm" => "x86_64-w64-mingw32".to_string(),
        "aarch64-pc-windows-gnullvm" => "aarch64-w64-mingw32".to_string(),
        "armv7-linux-androideabi" => "arm-linux-androideabi".to_string(),
        "riscv64gc-unknown-linux-gnu" | "riscv64a23-unknown-linux-gnu" => {
            "riscv64-linux-gnu".to_string()
        }
        "riscv64gc-unknown-linux-musl" => "riscv64-linux-musl".to_string(),
        s => s.to_string(),
    }
}

fn make_cmd(host: &str) -> &'static str {
    const GMAKE_HOSTS: &[&str] = &[
        "bitrig",
        "dragonfly",
        "freebsd",
        "netbsd",
        "openbsd",
        "chimera-linux",
    ];
    if GMAKE_HOSTS.iter().any(|i| host.contains(i)) {
        "gmake"
    } else if host.contains("windows") {
        "mingw32-make"
    } else {
        "make"
    }
}

struct BackgroundThreadSupport {
    always_enabled: bool,
}

impl BackgroundThreadSupport {
    fn new(target: &str) -> Option<Self> {
        let runtime_support = env::var("CARGO_FEATURE_BACKGROUND_THREADS_RUNTIME_SUPPORT").is_ok();
        let always_enabled = env::var("CARGO_FEATURE_BACKGROUND_THREADS").is_ok();

        if !runtime_support {
            assert!(
                !always_enabled,
                "enabling `background_threads` requires `background_threads_runtime_support`"
            );
            return None;
        }

        if NO_BG_THREAD_TARGETS.iter().any(|i| target.contains(i)) {
            warning!(
                "`background_threads_runtime_support` not supported for `{}`",
                target
            );
            if always_enabled {
                // jemalloc rejects `background_thread:true` on these targets
                // and its initialization never completes, so don't put it in
                // the default `malloc_conf`.
                warning!(
                    "`background_threads` not supported for `{}`; not enabling background threads by default",
                    target
                );
            }
            return Some(Self {
                always_enabled: false,
            });
        }

        Some(Self { always_enabled })
    }
}
