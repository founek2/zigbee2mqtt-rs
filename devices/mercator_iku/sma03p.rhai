// Mercator Ikuü SMA03P — Environmental sensor
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SMA03P").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_82ptnsd4" },
    ],
    model: "SMA03P",
    vendor: "Mercator Ikuü",
    description: "Environmental sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
