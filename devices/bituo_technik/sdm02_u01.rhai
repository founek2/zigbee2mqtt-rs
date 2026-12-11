// BITUO TECHNIK SDM02-U01 — Smart energy monitor for 2P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SDM02-U01").

import "local";

device(#{
    zigbee_model: ["SDM02X", "SDM02-2Z1"],
    model: "SDM02-U01",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 2P+N system",
    white_label: [
        #{ vendor: "Zemismart", model: "SDM02-2Z1", fingerprint: [#{ model_id: "SDM02-2Z1" }] },
    ],

    exposes: [
        e::numeric("power_phase_b", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase B"),
        e::numeric("power_reactive", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power"),
        e::numeric("power_reactive_phase_b", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power on phase B"),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
        e::numeric("power_apparent_phase_b", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power on phase B"),
        e::numeric("current_phase_b", access::STATE).with_label("Current phase B").with_unit("A").with_description("Instantaneous measured electrical current on phase B"),
        e::numeric("voltage_phase_b", access::STATE).with_label("Voltage phase B").with_unit("V").with_description("Measured electrical potential value on phase B"),
        e::numeric("power_factor_phase_b", access::STATE).with_description("Instantaneous measured power factor on phase B"),
        e::numeric("energy_phase_a", access::STATE_GET).with_unit("kWh").with_description("Energy phase A"),
        e::numeric("produced_energy_phase_a", access::STATE_GET).with_unit("kWh").with_description("Produced energy phase A"),
        e::numeric("energy_phase_b", access::STATE_GET).with_unit("kWh").with_description("Energy phase B"),
        e::numeric("produced_energy_phase_b", access::STATE_GET).with_unit("kWh").with_description("Produced energy phase B"),
        e::numeric("total_power", access::STATE).with_unit("W").with_description("Total Active Power"),
        e::numeric("total_power_reactive", access::STATE).with_unit("VAR").with_description("Total Reactive Power"),
        e::numeric("total_power_apparent", access::STATE).with_unit("VA").with_description("Total Apparent Power"),
    ],

    from_zigbee: [local::fz_total_power(), local::fz_energy_phases(), local::fz_electrical_measurement()],

    extend: [
        on_off(#{ power_on_behavior: false, description: "Toggle to 'On' to Zero the energy" }),
        electricity_meter(#{ fz_electrical_measurement: false, ac_frequency: true, power_factor: true, configure_reporting: false, produced_energy: true }),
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
