use heat_system::{HeatConfig, HeatSystem};

fn main() {
    let mut heat = HeatSystem::new(HeatConfig::default());
    heat.record_incident(2.5, 2);
    println!("Wanted level after incident: {}", heat.wanted_level());
    for second in 1..=8 {
        heat.tick(1.0);
        println!("Second {second}: heat={:.2}, level={}", heat.heat(), heat.wanted_level());
    }
}
