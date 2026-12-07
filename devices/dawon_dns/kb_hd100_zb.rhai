// Dawon DNS KB-HD100-ZB — IOT Card holder
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "KB-HD100-ZB").

device(#{
    zigbee_model: ["KB-HD100-ZB"],
    model: "KB-HD100-ZB",
    vendor: "Dawon DNS",
    description: "IOT Card holder",

    exposes: [
        e::binary("card", access::STATE_GET, true, false).with_description("Indicates if the card is inserted (= true) or not (= false)"),
        e::battery_low(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| #{ card: (msg.data.zonestatus & 1) > 0, battery_low: (msg.data.zonestatus & (1 << 3)) > 0 } }],
    to_zigbee: [#{ key: ["card"], convert_get: |key, meta| [zcl::read("ssIasZone", ["zoneState"])] }],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("ssIasZone", "zoneState", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
