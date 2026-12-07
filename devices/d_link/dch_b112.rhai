// D-Link DCH-B112 — Wireless smart door window sensor with vibration
// Port of the zigbee-herdsman-converters definition (src/devices/dlink.ts, "DCH-B112").

device(#{
    zigbee_model: ["DCH-B112"],
    model: "DCH-B112",
    vendor: "D-Link",
    description: "Wireless smart door window sensor with vibration",

    exposes: [
        e::battery_low(),
        e::contact(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| {
               let z = msg.data.zonestatus;
               #{ contact: !((z & 1) > 0), vibration: (z & (1 << 1)) > 0, tamper: (z & (1 << 2)) > 0, battery_low: (z & (1 << 3)) > 0 }
           } }, fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
