//! The electrical measurement presets (`e.power()`, `e.voltage_phase_b()`, ..).

use super::{Expose, access};

pub fn power() -> Expose {
    Expose::numeric("power", access::STATE)
        .with_unit("W")
        .with_description("Instantaneous measured power")
}
pub fn energy() -> Expose {
    Expose::numeric("energy", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of consumed energy")
}
pub fn voltage() -> Expose {
    Expose::numeric("voltage", access::STATE)
        .with_unit("V")
        .with_description("Measured electrical potential value")
}
pub fn current() -> Expose {
    Expose::numeric("current", access::STATE)
        .with_unit("A")
        .with_description("Instantaneous measured electrical current")
}
pub fn ac_frequency() -> Expose {
    Expose::numeric("ac_frequency", access::STATE)
        .with_label("AC frequency")
        .with_unit("Hz")
        .with_description("Measured electrical AC frequency")
}
pub fn produced_energy() -> Expose {
    Expose::numeric("produced_energy", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of produced energy")
}
pub fn power_factor() -> Expose {
    Expose::numeric("power_factor", access::STATE)
        .with_description("Instantaneous measured power factor")
}
pub fn energy_produced() -> Expose {
    Expose::numeric("energy_produced", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of produced energy")
}
pub fn power_phase_b() -> Expose {
    Expose::numeric("power_phase_b", access::STATE)
        .with_unit("W")
        .with_description("Instantaneous measured power on phase B")
}
pub fn power_phase_c() -> Expose {
    Expose::numeric("power_phase_c", access::STATE)
        .with_unit("W")
        .with_description("Instantaneous measured power on phase C")
}
pub fn power_apparent() -> Expose {
    Expose::numeric("power_apparent", access::STATE)
        .with_unit("VA")
        .with_description("Instantaneous measured apparent power")
}
pub fn voltage_phase_b() -> Expose {
    Expose::numeric("voltage_phase_b", access::STATE)
        .with_label("Voltage phase B")
        .with_unit("V")
        .with_description("Measured electrical potential value on phase B")
}
pub fn voltage_phase_c() -> Expose {
    Expose::numeric("voltage_phase_c", access::STATE)
        .with_label("Voltage phase C")
        .with_unit("V")
        .with_description("Measured electrical potential value on phase C")
}
pub fn current_phase_b() -> Expose {
    Expose::numeric("current_phase_b", access::STATE)
        .with_label("Current phase B")
        .with_unit("A")
        .with_description("Instantaneous measured electrical current on phase B")
}
pub fn current_phase_c() -> Expose {
    Expose::numeric("current_phase_c", access::STATE)
        .with_label("Current phase C")
        .with_unit("A")
        .with_description("Instantaneous measured electrical current on phase C")
}
