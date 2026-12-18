//! On Windows a local `Date` must use the time zone offset in force at its own
//! instant, not the one in force now (longbridge/nsh#6489). The engine used to
//! return today's bias for every instant, so in a zone with daylight time every
//! instant in the other half of the year was off by the daylight bias.
//!
//! The expected offset comes from `SystemTimeToTzSpecificLocalTime` for the
//! machine's zone, so the test checks whatever zone the machine is in; it only
//! catches the bug in a zone that observes daylight time.
#![cfg(windows)]

use rquickjs_core::{Context, Runtime};

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn SystemTimeToTzSpecificLocalTime(
        zone: *const core::ffi::c_void,
        utc: *const SystemTime,
        local: *mut SystemTime,
    ) -> i32;
}

/// Minutes from local time to UTC at 15th of `month` 2026, 16:00 UTC (as JS `getTimezoneOffset`).
fn expected_offset(month: u16) -> i64 {
    let utc = SystemTime {
        year: 2026,
        month,
        day: 15,
        hour: 16,
        ..Default::default()
    };
    let mut local = SystemTime::default();
    assert_ne!(
        unsafe { SystemTimeToTzSpecificLocalTime(core::ptr::null(), &utc, &mut local) },
        0
    );
    let utc_minutes = 15 * 1440 + 16 * 60;
    let local_minutes = local.day as i64 * 1440 + local.hour as i64 * 60 + local.minute as i64;
    utc_minutes - local_minutes
}

#[test]
fn local_date_uses_offset_at_its_instant() {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    let mut failures = Vec::new();
    context.with(|ctx| {
        for month in [1u16, 4, 7, 10] {
            let expected = expected_offset(month);
            let m = month - 1;
            let offset: i64 = ctx
                .eval(format!(
                    "new Date(Date.UTC(2026, {m}, 15, 16)).getTimezoneOffset()"
                ))
                .unwrap();
            println!("month {month}: getTimezoneOffset {offset}, expected {expected}");
            if offset != expected {
                failures.push(format!(
                    "getTimezoneOffset, month {month}: {offset} != {expected}"
                ));
            }
            let local_minutes = 16 * 60 - expected;
            let (h, min) = (local_minutes.div_euclid(60), local_minutes.rem_euclid(60));
            let utc: f64 = ctx
                .eval(format!("new Date(2026, {m}, 15, {h}, {min}).getTime()"))
                .unwrap();
            let want: f64 = ctx.eval(format!("Date.UTC(2026, {m}, 15, 16)")).unwrap();
            println!(
                "month {month}: new Date(2026, {m}, 15, {h}, {min}) - expected = {} min",
                (utc - want) / 60000.0
            );
            if utc != want {
                failures.push(format!(
                    "new Date(2026, {m}, 15, {h}, {min}): {utc} != {want}"
                ));
            }
        }
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
