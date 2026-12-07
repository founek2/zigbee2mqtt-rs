// BYUN M415-6C — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/byun.ts, "M415-6C").

device(#{
    zigbee_model: ["Windows switch  "],
    model: "M415-6C",
    vendor: "BYUN",
    description: "Smoke sensor",

    exposes: [
        e::smoke(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint == 1 && msg.data.zonestatus == 33 { #{ smoke: true } } else { () } }, #{ cluster: "pHMeasurement", types: ["attributeReport"],
           convert: |msg, meta| if msg.endpoint == 1 && msg.data.measuredValue == 0 { #{ smoke: false } } else { () } }],
});
