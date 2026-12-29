use xrs_clock::*;
fn tick(us: u64) -> Tick {
    Tick { epoch: 1, us }
}
fn clock() -> Clock {
    Clock::new(Policy {
        horizon_us: 2_000_000,
        max_uncertainty_us: 110,
        oscillator_ppm: 50,
    })
}
fn anchor() -> Anchor {
    Anchor {
        at: tick(0),
        program_us: 100,
        uncertainty_us: 10,
        rate_ppm: 1_000_000,
    }
}

#[test]
fn outage_and_expiry() {
    let mut c = clock();
    assert_eq!(c.estimate(tick(0)).unwrap().status, Status::NoReference);
    assert_eq!(c.observe(anchor()), Ok(None));
    assert_eq!(c.estimate(tick(0)).unwrap().status, Status::Observed);
    let e = c.estimate(tick(2_000_000)).unwrap();
    assert_eq!(
        (e.position_us, e.uncertainty_us),
        (Some(2_000_100), Some(110))
    );
    let stale = c.estimate(tick(2_000_001)).unwrap();
    assert_eq!((stale.status, stale.position_us), (Status::Stale, None));
    assert_eq!(
        c.observe(Anchor {
            at: tick(3_000_000),
            program_us: 4_000_000,
            ..anchor()
        }),
        Ok(None)
    );
}
#[test]
fn pause_and_slow_clock() {
    let mut c = clock();
    c.observe(Anchor {
        rate_ppm: 0,
        ..anchor()
    })
    .unwrap();
    assert_eq!(c.estimate(tick(600)).unwrap().position_us, Some(100));
    assert_eq!(
        c.observe(Anchor {
            at: tick(601),
            rate_ppm: 500_000,
            ..anchor()
        }),
        Ok(Some(0))
    );
    assert_eq!(c.estimate(tick(605)).unwrap().position_us, Some(102));
}
#[test]
fn uncertainty_is_rounded_up() {
    let mut c = clock();
    c.observe(Anchor {
        uncertainty_us: 110,
        ..anchor()
    })
    .unwrap();
    let e = c.estimate(tick(1)).unwrap();
    assert_eq!(
        (e.status, e.uncertainty_us, e.position_us),
        (Status::Degraded, Some(111), None)
    );
}
#[test]
fn epoch_and_backward_time() {
    let mut c = clock();
    c.observe(anchor()).unwrap();
    c.estimate(tick(100)).unwrap();
    assert_eq!(c.estimate(tick(99)), Err(ClockError::Reversed));
    let reboot = Tick { epoch: 2, us: 0 };
    assert_eq!(c.estimate(reboot), Err(ClockError::EpochChanged));
    assert_eq!(c.reset_epoch(tick(0)), Err(ClockError::NeedsNewEpoch));
    c.reset_epoch(reboot).unwrap();
    assert_eq!(c.estimate(reboot).unwrap().position_us, None);
}
#[test]
fn rejected_reference_preserves_last_position_and_drift() {
    let mut c = clock();
    c.observe(anchor()).unwrap();
    c.estimate(tick(100)).unwrap();
    assert_eq!(
        c.observe(Anchor {
            at: tick(110),
            program_us: 199,
            ..anchor()
        }),
        Err(ClockError::NeedsNewEpoch)
    );
    assert_eq!(
        c.observe(Anchor {
            at: tick(111),
            uncertainty_us: 111,
            ..anchor()
        }),
        Err(ClockError::UncertainAnchor)
    );
    assert_eq!(
        c.observe(Anchor {
            at: tick(112),
            program_us: 207,
            ..anchor()
        }),
        Ok(Some(-5))
    );
}
#[test]
fn overflow_is_not_a_position() {
    let mut c = clock();
    c.observe(Anchor {
        program_us: u64::MAX,
        ..anchor()
    })
    .unwrap();
    assert_eq!(c.estimate(tick(1)), Err(ClockError::Overflow));
}
