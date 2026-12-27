// HOBEIAN ZG-106Z — Light intensity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-106Z").

device(#{
    zigbee_model: ["ZG-106Z", "HS106Z"],
    fingerprint: [
        #{ model_id: "HS106Z" },
        #{ model_id: "HS106Z", manufacturer_name: "HYSYIOT" },
    ],
    model: "ZG-106Z",
    vendor: "HOBEIAN",
    description: "Light intensity sensor",
    white_label: [
        #{ vendor: "HYSYIOT", model: "HS106Z", description: "Light intensity sensor", fingerprint: [#{ model_id: "HS106Z" }, #{ model_id: "HS106Z", manufacturer_name: "HYSYIOT" }] },
    ],

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery(), tuya::fz_ts0222()],

    extend: [
        illuminance(),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
