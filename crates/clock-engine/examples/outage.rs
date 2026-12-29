use xrs_clock::*;
fn main() {
    let mut c = Clock::new(Policy {
        horizon_us: 3_000_000,
        max_uncertainty_us: 1000,
        oscillator_ppm: 50,
    });
    let tick = |us| Tick { epoch: 1, us };
    c.observe(Anchor {
        at: tick(0),
        program_us: 5_000_000,
        uncertainty_us: 100,
        rate_ppm: 1_000_000,
    })
    .unwrap();
    for us in [0, 1_000_000, 3_000_000, 4_000_000] {
        println!("{:?}", c.estimate(tick(us)).unwrap());
    }
}
