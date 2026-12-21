//! N6 calibration sequence. Host tests: rustc --edition=2021 --test n6_calibration.rs

pub(crate) fn calibrate(mut average: impl FnMut(bool, bool) -> i32, mut store: impl FnMut(bool, u16)) -> Option<()> {
    let mut bias = false;
    let mut measure = |differential: bool, bias: &mut bool| loop {
        let factor = average(differential, *bias) - if differential { 0x7ff } else { 0 };
        if factor > 0 {
            store(differential, factor as u16);
            return Some(());
        }
        if *bias {
            return None;
        }
        *bias = true;
    };
    measure(false, &mut bias)?;
    let bias_after_single = bias;
    measure(true, &mut bias)?;
    if bias != bias_after_single {
        measure(false, &mut bias)?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(samples: &[(bool, bool, i32)], expected: &[(bool, u16)], success: bool) {
        let mut input = samples.iter();
        let mut writes = Vec::new();
        let result = calibrate(
            |diff, bias| {
                let &(d, b, raw) = input.next().expect("unexpected conversion");
                assert_eq!((diff, bias), (d, b));
                raw
            },
            |diff, value| writes.push((diff, value)),
        );
        assert_eq!(input.next(), None);
        assert_eq!(writes, expected);
        assert_eq!(result.is_some(), success);
    }

    const S: bool = false;
    const D: bool = true;

    #[test]
    fn unchanged_bias_keeps_single() {
        check(&[(S, false, 3), (D, false, 2050)], &[(S, 3), (D, 3)], true);
        check(
            &[(S, false, 0), (S, true, 251), (D, true, 2173)],
            &[(S, 251), (D, 126)],
            true,
        );
    }

    #[test]
    fn differential_enables_bias() {
        for raw in [2046, 2047] {
            check(
                &[(S, false, 4), (D, false, raw), (D, true, 2173), (S, true, 256)],
                &[(S, 4), (D, 126), (S, 256)],
                true,
            );
        }
    }

    #[test]
    fn failure_stops_without_overwriting_factors() {
        check(&[(S, false, 0), (S, true, 0)], &[], false);
        check(&[(S, false, 4), (D, false, 2046), (D, true, 2047)], &[(S, 4)], false);
        check(
            &[(S, false, 4), (D, false, 2047), (D, true, 2173), (S, true, 0)],
            &[(S, 4), (D, 126)],
            false,
        );
    }
}
