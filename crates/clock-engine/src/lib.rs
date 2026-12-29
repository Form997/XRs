//! Deterministic, offline program clock. All timestamps are integer microseconds.
//! The caller authenticates observations and supplies the monotonic clock epoch.
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Tick {
    pub epoch: u64,
    pub us: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct Anchor {
    pub at: Tick,
    pub program_us: u64,
    pub uncertainty_us: u64,
    /// 1_000_000 means real time. Zero is a paused program.
    pub rate_ppm: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub horizon_us: u64,
    pub max_uncertainty_us: u64,
    pub oscillator_ppm: u32,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Status {
    NoReference,
    Observed,
    Predicting,
    Stale,
    Degraded,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Estimate {
    pub status: Status,
    pub position_us: Option<u64>,
    pub age_us: Option<u64>,
    pub uncertainty_us: Option<u64>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ClockError {
    Reversed,
    EpochChanged,
    Overflow,
    UncertainAnchor,
    NeedsNewEpoch,
}

pub struct Clock {
    policy: Policy,
    anchor: Option<Anchor>,
    last_tick: Option<Tick>,
    last_position: Option<u64>,
}

fn scale(time: u64, ppm: u32, round_up: bool) -> Result<u64, ClockError> {
    let n = u128::from(time) * u128::from(ppm);
    let value = (n + if round_up { 999_999 } else { 0 }) / 1_000_000;
    u64::try_from(value).map_err(|_| ClockError::Overflow)
}

impl Clock {
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            anchor: None,
            last_tick: None,
            last_position: None,
        }
    }

    fn validate_time(&self, now: Tick) -> Result<(), ClockError> {
        if let Some(last) = self.last_tick {
            if last.epoch != now.epoch {
                return Err(ClockError::EpochChanged);
            }
            if now.us < last.us {
                return Err(ClockError::Reversed);
            }
        }
        Ok(())
    }

    /// Explicitly discard the previous mapping on sleep, restart or program change.
    pub fn reset_epoch(&mut self, now: Tick) -> Result<(), ClockError> {
        if self.last_tick.is_some_and(|last| now.epoch <= last.epoch) {
            return Err(ClockError::NeedsNewEpoch);
        }
        self.last_tick = Some(now);
        self.last_position = None;
        self.anchor = None;
        Ok(())
    }

    pub fn estimate(&mut self, now: Tick) -> Result<Estimate, ClockError> {
        self.validate_time(now)?;
        let Some(anchor) = self.anchor else {
            self.last_tick = Some(now);
            return Ok(Estimate {
                status: Status::NoReference,
                position_us: None,
                age_us: None,
                uncertainty_us: None,
            });
        };
        let age = now.us - anchor.at.us;
        let uncertainty = anchor
            .uncertainty_us
            .checked_add(scale(age, self.policy.oscillator_ppm, true)?)
            .ok_or(ClockError::Overflow)?;
        let status = if age > self.policy.horizon_us {
            Status::Stale
        } else if uncertainty > self.policy.max_uncertainty_us {
            Status::Degraded
        } else if age == 0 {
            Status::Observed
        } else {
            Status::Predicting
        };
        let position = if matches!(status, Status::Observed | Status::Predicting) {
            Some(
                anchor
                    .program_us
                    .checked_add(scale(age, anchor.rate_ppm, false)?)
                    .ok_or(ClockError::Overflow)?,
            )
        } else {
            None
        };
        self.last_tick = Some(now);
        if position.is_some() {
            self.last_position = position;
        }
        Ok(Estimate {
            status,
            position_us: position,
            age_us: Some(age),
            uncertainty_us: Some(uncertainty),
        })
    }

    /// Accept a trusted anchor and report signed drift against a valid forecast.
    /// A backwards jump requires a deliberate epoch change. No player seek occurs.
    pub fn observe(&mut self, next: Anchor) -> Result<Option<i128>, ClockError> {
        self.validate_time(next.at)?;
        if next.uncertainty_us > self.policy.max_uncertainty_us {
            return Err(ClockError::UncertainAnchor);
        }
        if self.last_position.is_some_and(|p| next.program_us < p) {
            return Err(ClockError::NeedsNewEpoch);
        }
        let previous = self.estimate(next.at)?;
        let drift = previous
            .position_us
            .map(|p| i128::from(next.program_us) - i128::from(p));
        self.anchor = Some(next);
        self.last_position = Some(next.program_us);
        Ok(drift)
    }
}
