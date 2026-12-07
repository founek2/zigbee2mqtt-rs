// eWeLink WS01 — Rainfall sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "WS01").

device(#{
    zigbee_model: ["WS01"],
    model: "WS01",
    vendor: "eWeLink",
    description: "Rainfall sensor",

    exposes: [
        e::binary("rain", access::STATE, true, false).with_description("Indicates whether the device detected rainfall"),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint != 1 { () } else { #{ rain: (msg.data.zonestatus & 1) > 0 } } }],
});
