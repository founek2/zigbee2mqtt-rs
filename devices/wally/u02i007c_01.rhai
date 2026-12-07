// Wally U02I007C.01 — WallyHome multi-sensor
// Port of the zigbee-herdsman-converters definition (src/devices/wally.ts, "U02I007C.01").

device(#{
    zigbee_model: ["MultiSensor"],
    model: "U02I007C.01",
    vendor: "Wally",
    description: "WallyHome multi-sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::action(["on", "off"]),
        e::contact(),
        e::water_leak(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::temperature(), fz::humidity(), #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint != 1 { () } else { #{ contact: !((msg.data.zonestatus & 1) > 0) } } }, #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
           convert: |msg, meta| if msg.endpoint != 2 { () } else { #{ water_leak: (msg.data.zonestatus & 1) > 0 } } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
