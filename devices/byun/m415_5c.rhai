// BYUN M415-5C — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/byun.ts, "M415-5C").

device(#{
    zigbee_model: ["GAS  SENSOR     "],
    model: "M415-5C",
    vendor: "BYUN",
    description: "Gas sensor",

    exposes: [
        e::gas(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint == 1 && msg.data.zonestatus == 33 { #{ gas: true } } else { () } }, #{ cluster: "1034", types: ["raw"],
           convert: |msg, meta| if msg.endpoint == 1 && msg.data.raw.len() > 0 && msg.data.raw[0] == 24 { #{ gas: false } } else { () } }],
});
