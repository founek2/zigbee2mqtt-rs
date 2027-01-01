// Securifi PP-WHT-US — Peanut Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/securifi.ts, "PP-WHT-US").

device(#{
    zigbee_model: ["PP-WHT-US"],
    model: "PP-WHT-US",
    vendor: "Securifi",
    description: "Peanut Smart Plug",
    version: "0.0.1",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    extend: [
        custom_cluster("genScenes", 5, #{ "currentGroup": #{ id: 2, type: 33, write: true, required: true, max: 65527, "default": 0 } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acVoltageMultiplier: 180, acVoltageDivisor: 39321, acCurrentMultiplier: 72, acCurrentDivisor: 39321, acPowerMultiplier: 10255, acPowerDivisor: 39321 }, #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 110 }),
        reporting::rms_current(#{ endpoint: 1, change: 55 }),
        reporting::active_power(#{ endpoint: 1, change: 2 }),
    ],
});
