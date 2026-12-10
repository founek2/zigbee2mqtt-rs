// BITUO TECHNIK SPM01-U02 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SPM01-U02").

import "local";

device(#{
    zigbee_model: ["SPM01"],
    model: "SPM01-U02",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 1P+N system",

    exposes: [
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
    ],

    from_zigbee: [local::fz_electrical_measurement()],

    extend: [
        electricity_meter(#{ fz_electrical_measurement: false, ac_frequency: true, power_factor: true, configure_reporting: false, produced_energy: true }),
    ],

    configure: [
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 11 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 11 }),
        zcl::read("haElectricalMeasurement", ["acFrequencyDivisor", "acFrequencyMultiplier"], #{ endpoint: 11 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 11 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 11 }),
        zcl::bind("seMetering", #{ endpoint: 11 }),
    ],
});
