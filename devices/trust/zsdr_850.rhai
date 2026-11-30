// Trust ZSDR-850 — Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZSDR-850").

device(#{
    zigbee_model: ["ZSDR-850"],
    fingerprint: [
        #{ model_id: "SmokeSensor-EM", manufacturer_name: "Trust" },
    ],
    model: "ZSDR-850",
    vendor: "Trust",
    description: "Smoke detector",

    exposes: [
        e::smoke(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
