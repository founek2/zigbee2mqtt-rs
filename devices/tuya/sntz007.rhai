// Tuya SNTZ007 — Rechargeable Zigbee contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SNTZ007").

device(#{
    zigbee_model: ["RH3001"],
    fingerprint: [
        #{ type: "EndDevice", manufacturer_id: 4098, app_version: 66, endpoints: [#{ id: 1, profile_id: 260, device_id: 1026, input_clusters: [0, 10, 1, 1280], output_clusters: [25] }] },
    ],
    model: "SNTZ007",
    vendor: "Tuya",
    description: "Rechargeable Zigbee contact sensor",
    white_label: [
        #{ vendor: "BlitzWolf", model: "BW-IS2" },
    ],

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
