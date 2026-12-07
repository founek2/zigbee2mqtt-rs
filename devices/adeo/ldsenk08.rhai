// ADEO LDSENK08 — ENKI LEXMAN wireless smart door window sensor with vibration
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK08").

device(#{
    zigbee_model: ["LDSENK08"],
    model: "LDSENK08",
    vendor: "ADEO",
    description: "ENKI LEXMAN wireless smart door window sensor with vibration",

    exposes: [
        e::battery_low(),
        e::contact(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::tamper(),
        e::battery(),
        e::numeric("sensitivity", access::STATE_SET).with_description("Sensitivity of the motion sensor").with_value_min(0).with_value_max(4),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| {
               let z = msg.data.zonestatus;
               #{ contact: !((z & 1) > 0), vibration: (z & (1 << 1)) > 0, tamper: (z & (1 << 2)) > 0, battery_low: (z & (1 << 3)) > 0 }
           } }, fz::battery()],
    to_zigbee: [#{ key: ["sensitivity"],
           convert_set: |key, value, meta| #{ actions: [zcl::write("ssIasZone", 19, "uint8", value)], state: #{ sensitivity: value } } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
