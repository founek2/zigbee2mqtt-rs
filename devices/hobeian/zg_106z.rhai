// HOBEIAN ZG-106Z — Light intensity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-106Z").

device(#{
    zigbee_model: ["ZG-106Z"],
    model: "ZG-106Z",
    vendor: "HOBEIAN",
    description: "Light intensity sensor",

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery(), tuya::fz_ts0222()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
