// Tuya THE01860A — Temp & humidity flower sensor with illuminance
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "THE01860A").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_t9qqxn70" },
    ],
    model: "THE01860A",
    vendor: "Tuya",
    description: "Temp & humidity flower sensor with illuminance",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::humidity(), fz::battery(), fz::temperature()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
