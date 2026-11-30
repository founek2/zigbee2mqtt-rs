// Trust ZCTS-808 — Wireless contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZCTS-808").

device(#{
    fingerprint: [
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "Trust International B.V.\u0000" },
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "Trust International B.V." },
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "ADUROLIGHT" },
    ],
    model: "ZCTS-808",
    vendor: "Trust",
    description: "Wireless contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
