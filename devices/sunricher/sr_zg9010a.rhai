// Sunricher SR-ZG9010A — Door windows sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9010A").

device(#{
    fingerprint: [
        #{ model_id: "TERNCY-DC01", manufacturer_name: "Sunricher" },
        #{ model_id: "HK-SENSOR-CT-A", manufacturer_name: "Sunricher" },
    ],
    model: "SR-ZG9010A",
    vendor: "Sunricher",
    description: "Door windows sensor",

    exposes: [
        e::contact(),
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint != 1 { () } else { #{ contact: !((msg.data.zonestatus & 1) > 0) } } }, fz::battery()],
});
