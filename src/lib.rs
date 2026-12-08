#[derive(Clone, Copy, Debug)]
pub struct HeatConfig {
    pub max_level: u8,
    pub decay_per_second: f32,
}

impl Default for HeatConfig {
    fn default() -> Self { Self { max_level: 5, decay_per_second: 0.25 } }
}

#[derive(Debug)]
pub struct HeatSystem {
    config: HeatConfig,
    heat: f32,
}

impl HeatSystem {
    pub fn new(config: HeatConfig) -> Self {
        let config = HeatConfig { max_level: config.max_level.max(1), decay_per_second: config.decay_per_second.max(0.0) };
        Self { config, heat: 0.0 }
    }

    pub fn record_incident(&mut self, severity: f32, witnesses: u32) {
        if !severity.is_finite() || severity <= 0.0 { return; }
        let witness_multiplier = 1.0 + witnesses.min(10).saturating_sub(1) as f32 * 0.2;
        self.heat = (self.heat + severity * witness_multiplier).min(self.config.max_level as f32);
    }

    pub fn tick(&mut self, elapsed_seconds: f32) {
        if !elapsed_seconds.is_finite() || elapsed_seconds <= 0.0 { return; }
        self.heat = (self.heat - self.config.decay_per_second * elapsed_seconds).max(0.0);
    }

    pub fn wanted_level(&self) -> u8 { self.heat.floor() as u8 }
    pub fn heat(&self) -> f32 { self.heat }
    pub fn is_searching(&self) -> bool { self.heat >= 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn witnesses_increase_heat() {
        let mut solo = HeatSystem::new(HeatConfig::default());
        let mut crowd = HeatSystem::new(HeatConfig::default());
        solo.record_incident(1.0, 1);
        crowd.record_incident(1.0, 3);
        assert!(crowd.heat() > solo.heat());
        assert_eq!(crowd.wanted_level(), 1);
    }

    #[test]
    fn heat_decays_to_zero() {
        let mut system = HeatSystem::new(HeatConfig { max_level: 5, decay_per_second: 0.5 });
        system.record_incident(2.0, 1);
        system.tick(2.0);
        assert_eq!(system.heat(), 1.0);
        system.tick(10.0);
        assert_eq!(system.heat(), 0.0);
        assert!(!system.is_searching());
    }

    #[test]
    fn clamps_to_configured_maximum() {
        let mut system = HeatSystem::new(HeatConfig { max_level: 3, decay_per_second: 0.25 });
        system.record_incident(99.0, 1);
        assert_eq!(system.heat(), 3.0);
        assert_eq!(system.wanted_level(), 3);
    }

    #[test]
    fn ignores_invalid_events() {
        let mut system = HeatSystem::new(HeatConfig::default());
        system.record_incident(f32::NAN, 1);
        system.record_incident(-2.0, 1);
        system.tick(-1.0);
        assert_eq!(system.heat(), 0.0);
    }
}
