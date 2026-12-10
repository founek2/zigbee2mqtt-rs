// BITUO TECHNIK SPM01-U00 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SPM01-U00").

import "local";

device(#{
    zigbee_model: ["SPM01-E0"],
    model: "SPM01-U00",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 1P+N system",

    exposes: [
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
    ],

    from_zigbee: [local::fz_electrical_measurement()],

    extend: [
        identify(),
        on_off(#{ power_on_behavior: false, description: "Toggle to 'On' to Zero the energy" }),
        electricity_meter(#{ fz_electrical_measurement: false, ac_frequency: true, power_factor: true, configure_reporting: false, produced_energy: true }),
    ],

    configure: [
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 10 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 10 }),
        zcl::read("haElectricalMeasurement", ["acFrequencyDivisor", "acFrequencyMultiplier"], #{ endpoint: 10 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 10 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 10 }),
        zcl::bind("seMetering", #{ endpoint: 10 }),
    ],
});
