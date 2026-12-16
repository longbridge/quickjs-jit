//! `of` is an ordinary identifier outside a `for (… of …)` head. The
//! arrow-function lookahead must read a `/` after it as division, not as the
//! start of a regular expression (minifiers can rename any variable to `of`).

use rquickjs_core::{Context, Runtime};

fn eval_i32(source: &str) -> i32 {
    let rt = Runtime::new().unwrap();
    let ctx = Context::full(&rt).unwrap();
    ctx.with(|ctx| ctx.eval::<i32, _>(source).unwrap())
}

#[test]
fn of_identifier_divides_inside_parens() {
    assert_eq!(
        eval_i32("const of = 4; const half = () => ({ w: of / 2 }); half().w"),
        2
    );
    assert_eq!(eval_i32("const of = 8; (of / 2)"), 4);
    assert_eq!(eval_i32("const of = 8; ((a = of / 2 / 2) => a)()"), 2);
    assert_eq!(eval_i32("const o = { of: 6 }; ((a = o.of / 3) => a)()"), 2);
    // A template literal later on the line must not be lexed as code.
    assert_eq!(
        eval_i32("const of = 4; ((a = of / 2, b = `x-[4px]`) => a)()"),
        2
    );
}

#[test]
fn for_of_with_regexp_still_parses() {
    assert_eq!(
        eval_i32("let n = 0; for (const x of /a/.exec('a')) n += x.length; n"),
        1
    );
    assert_eq!(
        eval_i32("let n = 0; for (const [a] of [[1], [2]]) n += a; n"),
        3
    );
    assert_eq!(
        eval_i32("let n = 0; ((xs) => { for (const x of /b/.exec('b')) n++; })(); n"),
        1
    );
}
