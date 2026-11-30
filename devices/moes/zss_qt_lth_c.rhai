// Moes ZSS-QT-LTH-C — Smart 3-in-1 brightness, temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZSS-QT-LTH-C").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_ubuikmgo" },
    ],
    model: "ZSS-QT-LTH-C",
    vendor: "Moes",
    description: "Smart 3-in-1 brightness, temperature and humidity sensor",

    extend: [
        battery(),
        temperature(),
        humidity(),
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
