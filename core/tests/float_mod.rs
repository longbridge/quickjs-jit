//! `%` with a float64 operand takes the interpreter's numeric fast path
//! (patch 0039); results must match ECMA-262 Number::remainder, including the
//! sign of zero, non-integral operands, NaN/Infinity and values at 2^53.

use rquickjs_core::{Context, Runtime};

const SCRIPT: &str = r#"
const big = 7919 * 999999;
const cases = [
 [big, 500000], [-big, 500000], [big, -500000], [-big, -500000],
 [4.5 - 0.5, 2], [-4.5 + 0.5, 2], [-0, 5], [0.0 * -1, 3.5], [-6 * 1.0, 3],
 [2 ** 53 - 1, 3.0], [2 ** 53, 3.0], [2 ** 53 + 2, 3.0], [-(2 ** 53) + 1, 7.0], [1e300, 3.0],
 [0.5 + 0, 0.2], [5.5, 2], [-5.5, 2], [7.0 * 1, 0], [7.0 * 1, -0], [NaN, 2], [Infinity, 2], [5.0 * 1, Infinity], [-5.0 * 1, -Infinity],
 [1, 1e-300], [3 * 1.0, 2 ** 53 + 2], [2 ** 31 * 1.0, 2 ** 31 * 1.0], [-(2 ** 31) * 1.0, -1.0],
];
const r = cases.map(([a, b]) => { const v = a % b; return Object.is(v, -0) ? "-0" : String(v); });
r.join(",");
"#;

const EXPECTED: &str = "492081,-492081,492081,-492081,0,-0,-0,-0,-0,1,2,1,-3,0,0.09999999999999998,1.5,-1.5,NaN,NaN,NaN,NaN,5,-5,8.963186528039712e-301,3,0,-0";

#[test]
fn float_remainder_matches_spec() {
    let rt = Runtime::new().unwrap();
    let ctx = Context::full(&rt).unwrap();
    ctx.with(|ctx| {
        let got: String = ctx.eval(SCRIPT).unwrap();
        assert_eq!(got, EXPECTED);
    });
}
