// Moes ZSS-ZK-THL — Smart temperature and humidity meter with display
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZSS-ZK-THL").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TYZB01_kvwjujy9" },
        #{ model_id: "TS0222", manufacturer_name: "_TYZB01_ftdkanlj" },
    ],
    model: "ZSS-ZK-THL",
    vendor: "Moes",
    description: "Smart temperature and humidity meter with display",

    exposes: [
        e::battery(),
        e::humidity(),
        e::temperature(),
    ],

    from_zigbee: [fz::battery(), fz::humidity(), fz::temperature()],

    extend: [
        illuminance(),
    ],
});
