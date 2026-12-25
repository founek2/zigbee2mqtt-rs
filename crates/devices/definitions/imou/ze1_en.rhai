// IMOU ZE1-EN — Wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZE1-EN").

device(#{
    zigbee_model: ["ZE1-EN"],
    model: "ZE1-EN",
    vendor: "IMOU",
    description: "Wireless switch",

    extend: [
        battery(),
        // imouAlarmButton(): zone status 2 is a press
        extend(#{
            exposes: [e::action(["press"])],
            from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
                convert: |msg, meta| if msg.data.zonestatus == 2 { #{ action: "press" } } else { #{} } }],
        }),
    ],
});
