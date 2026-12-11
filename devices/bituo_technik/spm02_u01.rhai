// BITUO TECHNIK SPM02-U01 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SPM02-U01").

import "local";

device(#{
    zigbee_model: ["SPM02X001", "SPM02X", "SPM02-3Z3"],
    model: "SPM02-U01",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 3P+N system",
    white_label: [
        #{ vendor: "Zemismart", model: "SPM02-3Z3", fingerprint: [#{ model_id: "SPM02-3Z3" }] },
    ],

    exposes: [
        e::numeric("power_reactive", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power"),
        e::numeric("power_reactive_phase_b", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power on phase B"),
        e::numeric("power_reactive_phase_c", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power on phase C"),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
        e::numeric("power_apparent_phase_b", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power on phase B"),
        e::numeric("power_apparent_phase_c", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power on phase C"),
        e::numeric("power_factor_phase_b", access::STATE).with_description("Instantaneous measured power factor on phase B"),
        e::numeric("power_factor_phase_c", access::STATE).with_description("Instantaneous measured power factor on phase C"),
        e::numeric("total_power", access::STATE).with_unit("W").with_description("Total Active Power"),
        e::numeric("total_power_reactive", access::STATE).with_unit("VAR").with_description("Total Reactive Power"),
        e::numeric("total_power_apparent", access::STATE).with_unit("VA").with_description("Total Apparent Power"),
        e::numeric("energy_phase_a", access::STATE_GET).with_unit("kWh").with_description("Energy phase A"),
        e::numeric("produced_energy_phase_a", access::STATE_GET).with_unit("kWh").with_description("Produced energy phase A"),
        e::numeric("energy_phase_b", access::STATE_GET).with_unit("kWh").with_description("Energy phase B"),
        e::numeric("produced_energy_phase_b", access::STATE_GET).with_unit("kWh").with_description("Produced energy phase B"),
        e::numeric("energy_phase_c", access::STATE_GET).with_unit("kWh").with_description("Energy phase C"),
        e::numeric("produced_energy_phase_c", access::STATE_GET).with_unit("kWh").with_description("Produced energy phase C"),
    ],

    from_zigbee: [local::fz_total_power(), local::fz_energy_phases(), local::fz_electrical_measurement()],

    extend: [
        on_off(#{ power_on_behavior: false, description: "Toggle to 'On' to Zero the energy" }),
        electricity_meter(#{ fz_electrical_measurement: false, three_phase: true, produced_energy: true, ac_frequency: true, power_factor: true, configure_reporting: false }),
    ],

    configure: [
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acFrequencyDivisor", "acFrequencyMultiplier"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
    ],
});
