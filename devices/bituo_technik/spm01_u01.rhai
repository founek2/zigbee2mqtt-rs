// BITUO TECHNIK SPM01-U01 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SPM01-U01").

import "local";

device(#{
    zigbee_model: ["SPM01X001", "SPM01X", "SPM01-1Z2"],
    model: "SPM01-U01",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 1P+N system",
    white_label: [
        #{ vendor: "Zemismart", model: "SPM01-1Z2", fingerprint: [#{ model_id: "SPM01-1Z2" }] },
    ],
    ota: true,

    exposes: [
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
    ],

    from_zigbee: [local::fz_electrical_measurement()],

    extend: [
        on_off(#{ power_on_behavior: false, description: "Toggle to 'On' to Zero the energy" }),
        electricity_meter(#{ fz_electrical_measurement: false, produced_energy: true, ac_frequency: true, power_factor: true, configure_reporting: false }),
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
