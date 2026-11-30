// Heiman HS1VS-EF — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1VS-EF").

device(#{
    fingerprint: [
        #{ model_id: "Vibration-EF_3.0", manufacturer_name: "HEIMAN" },
        #{ model_id: "Vibration-EF-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS1VS-EF",
    vendor: "Heiman",
    description: "Vibration sensor",

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_vibration_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
