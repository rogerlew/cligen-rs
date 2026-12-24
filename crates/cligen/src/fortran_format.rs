//! Origin-Class: CLIGEN-5.32.3-Public-Domain (behavioral surface)
//! Migration-Method: output-format adjudication (the §1.3 discipline
//!   applied to formatted output): gfortran's F/I edit-descriptor
//!   emission, pinned empirically against the reference runtime
//! Precision-Map: exact integer decimal arithmetic over the f32's
//!   binary value — no float rounding of any kind
//! Faithful-Acceptance: descriptor sweep bit-exact text equality
//!   (6.37M probe lines × 9 descriptors, format-rounding-adjudication
//!   artifact) + the 12-golden byte-parity gate
//!
//! Adjudicated semantics (Ran, 2026-07-09, pinned gfortran profile):
//! - F(w.d) rounds the **exact binary value** to `d` decimals with
//!   **ties-to-even** (verified on exact binary halves: 0.25→0.2,
//!   0.75→0.8, 2.5→"2.", 3.5→"4.", 0.0625→0.06).
//! - `d = 0` emits a trailing decimal point ("619.", "  0.").
//! - The sign of negative zero is preserved ("-0.0").
//! - If the rendering exceeds the width, the leading zero of "0." /
//!   "-0." is dropped ("-.00", "-.00017"); if it still exceeds, the
//!   field fills with asterisks.
//! - I(w) right-justifies; overflow fills with asterisks.

/// Fortran `Fw.d` output editing of an f32.
pub fn f_edit(v: f32, w: usize, d: usize) -> String {
    let mut out = String::with_capacity(w);
    append_f(&mut out, v, w, d);
    out
}

/// Append one F field directly to the record without allocating a field string.
pub(crate) fn append_f(out: &mut String, v: f32, w: usize, d: usize) {
    let bits = v.to_bits();
    let neg = bits & 0x8000_0000 != 0;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let man = (bits & 0x007F_FFFF) as u128;
    // Exact value = m * 2^e.
    let (m, e): (u128, i32) = if exp == 0 {
        (man, -126 - 23)
    } else if exp == 0xFF {
        // Inf/NaN never reach the .cli surface; fail closed.
        panic!("f_edit: non-finite value");
    } else {
        (man | 0x0080_0000, exp - 127 - 23)
    };
    let pow10 = 10u128.pow(d as u32);
    // n = round_half_even(|v| * 10^d) in exact integer arithmetic.
    let n: u128 = if m == 0 {
        0
    } else if e >= 0 {
        m.checked_shl(e as u32)
            .and_then(|x| x.checked_mul(pow10))
            .unwrap_or(u128::MAX) // forces asterisk fill below
    } else {
        let shift = (-e) as u32;
        if shift >= 128 {
            0 // below any representable rounding threshold
        } else {
            let num = m * pow10;
            let den = 1u128 << shift;
            let q = num >> shift;
            let r = num & (den - 1);
            // ties-to-even on the exact remainder
            match (2 * r).cmp(&den) {
                std::cmp::Ordering::Greater => q + 1,
                std::cmp::Ordering::Equal => q + (q & 1),
                std::cmp::Ordering::Less => q,
            }
        }
    };
    append_field(out, n, neg, w, Some(d));
}

/// Fortran `Iw` output editing.
pub fn i_edit(v: i64, w: usize) -> String {
    let mut out = String::with_capacity(w);
    append_i(&mut out, v, w);
    out
}

pub(crate) fn append_i(out: &mut String, v: i64, w: usize) {
    append_field(out, v.unsigned_abs().into(), v < 0, w, None);
}

// Fill from the right. A u128 has at most 39 digits. Allow one extra
// leading zero, the decimal point and a sign. The descriptor controls
// padding outside the buffer, including widths larger than the number.
fn append_field(
    out: &mut String,
    mut n: u128,
    negative: bool,
    width: usize,
    decimals: Option<usize>,
) {
    let mut buf = [0u8; 42];
    let mut start = buf.len();
    if let Some(d) = decimals {
        for _ in 0..d {
            start -= 1;
            buf[start] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        start -= 1;
        buf[start] = b'.';
    }
    // gfortran suppresses the zero before the decimal point only when
    // required to fit. Integers always have at least one digit.
    if n != 0 || decimals.is_none() || buf.len() - start + usize::from(negative) < width {
        loop {
            start -= 1;
            buf[start] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
    }
    if negative {
        start -= 1;
        buf[start] = b'-';
    }
    let used = buf.len() - start;
    if used > width {
        out.extend(std::iter::repeat_n('*', width));
        return;
    }
    out.extend(std::iter::repeat_n(' ', width - used));
    out.push_str(std::str::from_utf8(&buf[start..]).expect("ASCII decimal field"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_and_suppressed_zero_respect_field_width() {
        assert_eq!(i_edit(i64::MIN, 20), i64::MIN.to_string());
        assert_eq!(i_edit(-10, 2), "**");
        assert_eq!(i_edit(0, 1), "0");
        assert_eq!(i_edit(42, 80), format!("{:80}", 42));
        assert_eq!(f_edit(-0.0, 4, 2), "-.00");
        assert_eq!(f_edit(-0.0, 3, 2), "***");
        assert_eq!(f_edit(0.0, 1, 0), ".");
    }
}
