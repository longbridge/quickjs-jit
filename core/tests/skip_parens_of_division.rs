//! Regression tests for `js_parse_skip_parens_token()` lookahead when a
//! variable named `of` (or a keyword property name, or a template literal) is
//! divided inside parentheses (longbridge/nsh#6350).

use rquickjs_core::{context::EvalOptions, Context, Module, Runtime};

fn eval_string(source: &str) -> String {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        let value = ctx.eval::<String, _>(source).unwrap_or_else(|err| {
            panic!("eval failed for `{source}`: {err:?} ({:?})", ctx.catch())
        });
        assert!(
            !ctx.has_exception(),
            "pending exception left after `{source}`: {:?}",
            ctx.catch()
        );
        value
    })
}

fn compile_module(source: &str) {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        Module::declare(ctx.clone(), "repro.js", source).unwrap_or_else(|err| {
            panic!(
                "module compile failed for `{source}`: {err:?} ({:?})",
                ctx.catch()
            )
        });
        assert!(
            !ctx.has_exception(),
            "pending exception left after compiling module `{source}`: {:?}",
            ctx.catch()
        );
    });
}

#[test]
fn division_after_of_identifier_inside_parens() {
    // Exact repro from longbridge/nsh#6350 (both script eval and ES module compile).
    assert_eq!(
        eval_string(
            "(() => { const of = 4; const half = () => ({ width: of / 2 }); return String(half().width); })()"
        ),
        "2"
    );
    compile_module(
        "export default function App() {\n  const of = 4;\n  const half = () => ({ width: of / 2 });\n  return String(half().width);\n}\n",
    );

    // Minified single-line variant: a second `/` later on the same line used to
    // let the bogus regexp succeed, swallowing `}` and mis-lexing subsequent
    // template literals.
    let minified = "export const run = () => { const of = 8; const f = () => ({ borderRadius: of / 2, gap: of / 4, cls: `rounded-[4px]` }); const r = f(); return `${r.borderRadius},${r.gap},${r.cls}`; };";
    compile_module(minified);
    assert_eq!(
        eval_string(
            "(() => { const of = 8; const f = () => ({ borderRadius: of / 2, gap: of / 4, cls: `rounded-[4px]` }); const r = f(); return `${r.borderRadius},${r.gap},${r.cls}`; })()"
        ),
        "4,2,rounded-[4px]"
    );

    // Arrow parameter default, bare parenthesized expression, ternary, ASI, and
    // object/class method named `for`.
    assert_eq!(
        eval_string(
            "(() => { const of = 10; const f = (a = of / 2, b = of / 5) => a + b; return String(f()); })()"
        ),
        "7"
    );
    assert_eq!(
        eval_string("(() => { const of = 12; return String((of / 3)); })()"),
        "4"
    );
    assert_eq!(
        eval_string("(() => { let of = 12; return String((of /= 3)); })()"),
        "4"
    );
    // Sloppy-mode `yield / 2`: even when lookahead scans `/` as a regexp and
    // fails, it clears the pending exception so the real parse succeeds cleanly.
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        let mut opts = EvalOptions::default();
        opts.strict = false;
        let out: String = ctx
            .eval_with_options(
                "(function() { var yield = 8; return String((yield / 2)); })()",
                opts,
            )
            .unwrap();
        assert_eq!(out, "4");
        assert!(
            !ctx.has_exception(),
            "pending exception left after sloppy yield division: {:?}",
            ctx.catch()
        );
        // Genuine syntax errors must still be reported by the main parser.
        assert!(ctx.eval::<String, _>("(/unterminated\n)").is_err());
        let _ = ctx.catch();
    });
    assert_eq!(
        eval_string(
            "(() => { const of = 6; const f = (x) => (x ? of / 2 : of / 3); return `${f(true)},${f(false)}`; })()"
        ),
        "3,2"
    );
    assert_eq!(
        eval_string(
            "(() => { const of = 8; const noop = () => {}; const f = (function() {\n  noop()\n  return of / 2\n}); return String(f()); })()"
        ),
        "4"
    );
    assert_eq!(
        eval_string(
            "(() => { const of = 8; const o = ({ for(a = of / 2) { return a; } }); return String(o.for()); })()"
        ),
        "4"
    );
}

#[test]
fn division_after_property_keywords_and_templates_inside_parens() {
    assert_eq!(
        eval_string(
            "(() => { const o = { if: 8, return: 4, of: 6, yield: 10 }; const f = (a = o.if / 2, b = o?.return / 2, c = o.of / 2, d = o.yield / 2) => a + b + c + d; return String(f()); })()"
        ),
        "14"
    );
    assert_eq!(
        eval_string("(() => { const o = { if: 8 }; return String((o.if / 2)); })()"),
        "4"
    );
    assert_eq!(
        eval_string("(() => { const of = 8; const o = { for(x) { return x; } }; return String((o.for(of / 2))); })()"),
        "4"
    );
    // Complete template literal followed by division, vs regexp inside `${...}`.
    assert_eq!(eval_string("String((`8` / 2))"), "4");
    assert_eq!(eval_string("String((`${'8'}` / 2))"), "4");
    assert_eq!(eval_string("String((`${/a\\/b/.source}`))"), "a\\/b");
    assert_eq!(
        eval_string(
            "(() => { const f = (a = `8` / 2, b = `${/[)]/.source}`) => `${a}:${b}`; return f(); })()"
        ),
        "4:[)]"
    );
}

#[test]
fn for_loops_distinguish_of_keyword_from_of_variable() {
    // C-style `for` headers dividing a variable named `of`.
    assert_eq!(
        eval_string(
            "(() => { const of = 8; let s = 0; for (let i = of / 2; i < of; i++) s += i; return String(s); })()"
        ),
        "22"
    );
    assert_eq!(
        eval_string(
            "(() => { const of = 4; let n = 0; for (of / 2; n < of / 2; n++) {} return String(n); })()"
        ),
        "2"
    );
    assert_eq!(
        eval_string(
            "(() => { const o = { of: 6 }; let n = 0; for (o.of / 2; n < o.of / 2; n++) {} return String(n); })()"
        ),
        "3"
    );

    // `for...of` whose RHS starts with a regexp containing `;` or `)`:
    // lookahead must treat `of` as the keyword so `;` does not set
    // `SKIP_HAS_SEMI` and `)` does not close `(`.
    assert_eq!(
        eval_string(
            "(() => { let out = []; for (let x of /[;)]/.source) out.push(x); return out.join(''); })()"
        ),
        "[;)]"
    );
    assert_eq!(
        eval_string(
            "(() => { let out = []; for (const [x] of /[;)]/.source) out.push(x); return out.join(''); })()"
        ),
        "[;)]"
    );
    assert_eq!(
        eval_string(
            "(() => { let out = []; const f = (a = (() => { for (let x of /[)]/g.source) out.push(x); return out.length; })()) => a; return String(f()); })()"
        ),
        "3"
    );
    // `of` as the loop variable itself in `for...of`.
    assert_eq!(
        eval_string(
            "(() => { let out = ''; for (let of of /;/.source) out += of; return out; })()"
        ),
        ";"
    );
    assert_eq!(
        eval_string(
            "(() => { let out = ''; for (var of of /;/.source) out += of; return out; })()"
        ),
        ";"
    );
    assert_eq!(
        eval_string(
            "(() => { let out = ''; let of; for (of of /;/.source) out += of; return out; })()"
        ),
        ";"
    );
    assert_eq!(
        eval_string(
            "(() => { let out = ''; for (const [of] of /;/.source) out += of; return out; })()"
        ),
        ";"
    );
    // Nested destructuring default dividing `of` inside a `for...of` header whose RHS has `/;/`.
    assert_eq!(
        eval_string(
            "(() => { const of = 6; let sum = 0; for (const { a = of / 2 } of /;/.source) sum += a; return String(sum); })()"
        ),
        "3"
    );
    // `for await (... of /[)]/)` inside an arrow function parens lookahead.
    assert_eq!(
        eval_string(
            "(() => { const fn = (x = async () => { let s = ''; for await (const c of /[)]/g.source) s += c; return s; }) => typeof x; return fn(); })()"
        ),
        "function"
    );
}
