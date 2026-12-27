// BITUO TECHNIK SDM01B-U01 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/bituo_technik.ts, "SDM01B-U01").

import "local";

device(#{
    zigbee_model: ["SDM01B"],
    model: "SDM01B-U01",
    vendor: "BITUO TECHNIK",
    description: "Smart energy monitor for 1P+N system",

    exposes: [
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
    ],

    from_zigbee: [local::fz_electrical_measurement()],

    extend: [
        identify(),
        on_off(#{ power_on_behavior: false, description: "Toggle to 'On' to Zero the energy" }),
        electricity_meter(#{ fz_electrical_measurement: false, produced_energy: true, ac_frequency: true, power_factor: true, configure_reporting: false }),
    ],

    configure: [
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1, frequency: true }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
    ],
});
