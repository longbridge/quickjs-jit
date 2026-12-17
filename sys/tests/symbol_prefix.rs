//! QuickJS's global C symbols must not clash with other C libraries linked
//! into the same binary (longbridge/nsh#6464).

use core::ffi::{c_char, c_int, c_void};
use std::{ffi::CString, process::abort};

use rquickjs_sys as qjs;

// The four MuJS allocator helpers, with MuJS's signatures. Before QuickJS's
// copies were renamed, this test binary either failed to link or QuickJS
// called these instead of its own allocator.
#[no_mangle]
pub extern "C" fn js_malloc(_state: *mut c_void, _size: c_int) -> *mut c_void {
    foreign_symbol_called("js_malloc")
}

#[no_mangle]
pub extern "C" fn js_realloc(_state: *mut c_void, _ptr: *mut c_void, _size: c_int) -> *mut c_void {
    foreign_symbol_called("js_realloc")
}

#[no_mangle]
pub extern "C" fn js_free(_state: *mut c_void, _ptr: *mut c_void) {
    foreign_symbol_called("js_free")
}

#[no_mangle]
pub extern "C" fn js_strdup(_state: *mut c_void, _s: *const c_char) -> *mut c_char {
    foreign_symbol_called("js_strdup")
}

fn foreign_symbol_called(name: &str) -> ! {
    eprintln!("QuickJS called the foreign `{name}` linked next to it");
    abort()
}

#[test]
fn quickjs_does_not_call_foreign_js_allocator_symbols() {
    unsafe {
        let rt = qjs::JS_NewRuntime();
        assert!(!rt.is_null());
        let ctx = qjs::JS_NewContext(rt);
        assert!(!ctx.is_null());

        let source = CString::new(
            "let a = []; for (let i = 0; i < 1000; i++) a.push('x' + i); \
             /a+b/.test('aaab') ? a.join(',').length : -1",
        )
        .unwrap();
        let filename = CString::new("symbol_prefix.js").unwrap();
        let value = qjs::JS_Eval(
            ctx,
            source.as_ptr(),
            source.as_bytes().len() as _,
            filename.as_ptr(),
            qjs::JS_EVAL_TYPE_GLOBAL as c_int,
        );
        let mut length = 0;
        assert_eq!(qjs::JS_ToInt32(ctx, &mut length, value), 0);
        assert_eq!(length, 4889);

        // The Rust names still reach QuickJS's renamed allocator.
        let ptr = qjs::js_malloc(ctx, 64);
        assert!(!ptr.is_null());
        let ptr = qjs::js_realloc(ctx, ptr, 128);
        assert!(!ptr.is_null());
        qjs::js_free(ctx, ptr);
        let copy = qjs::js_strdup(ctx, filename.as_ptr());
        assert!(!copy.is_null());
        qjs::js_free(ctx, copy.cast());

        qjs::JS_FreeContext(ctx);
        qjs::JS_FreeRuntime(rt);
    }
}

/// Every global defined in `libquickjs.a` is in the `JS_` namespace or carries
/// the `qjsjit_` prefix. A new plain name after a QuickJS update fails here;
/// add it to `PREFIXED_SYMBOLS` in `build.rs`. Checks the current target and
/// features only.
#[cfg(all(unix, not(target_family = "wasm")))]
#[test]
fn libquickjs_exports_only_prefixed_globals() {
    let archive = std::path::Path::new(env!("OUT_DIR")).join("libquickjs.a");
    let output = match std::process::Command::new("nm")
        .args(["-g", "-P"])
        .arg(&archive)
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("skipping: `nm` is not installed");
            return;
        }
        Err(error) => panic!("running nm on {}: {error}", archive.display()),
    };
    assert!(
        output.status.success(),
        "nm failed on {}: {}",
        archive.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let underscore = cfg!(target_vendor = "apple");
    let defined: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?;
            let kind = fields.next()?;
            // Archive member headers end in `:`; `U` is an undefined reference.
            (!name.ends_with(':') && kind != "U").then_some(name)
        })
        .map(|name| match underscore {
            true => name.strip_prefix('_').unwrap_or(name),
            false => name,
        })
        .map(str::to_owned)
        .collect();
    assert!(
        defined.iter().any(|name| name.starts_with("qjsjit_")),
        "nm listed no prefixed globals in {}",
        archive.display()
    );
    let plain: Vec<_> = defined
        .iter()
        .filter(|name| {
            !(name.starts_with("JS_")
                || name.starts_with("__JS")
                || name.starts_with("qjsjit_")
                // AddressSanitizer metadata: `__odr_asan_gen_qjsjit_*`,
                // `___asan_globals_registered`, and the
                // `__start_asan_globals` / `__stop_asan_globals` section bounds.
                || (name.starts_with("__") && name.contains("asan"))
                // GCC's i686 PIC thunks.
                || name.starts_with("__x86."))
        })
        .collect();
    assert!(
        plain.is_empty(),
        "libquickjs.a exports globals outside the JS_/qjsjit_ namespaces: {plain:?}"
    );
}
