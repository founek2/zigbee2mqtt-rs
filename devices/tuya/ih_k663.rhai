// Tuya IH-K663 — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "IH-K663").

device(#{
    fingerprint: [
        #{ model_id: "TS0041", manufacturer_name: "_TZ3000_fa9mlvja" },
    ],
    model: "IH-K663",
    vendor: "Tuya",
    description: "Smart button",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
