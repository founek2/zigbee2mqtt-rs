// SmartThings IM6001-BTP01 — Button
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "IM6001-BTP01").

device(#{
    zigbee_model: ["button"],
    model: "IM6001-BTP01",
    vendor: "SmartThings",
    description: "Button",

    exposes: [
        e::action(["off", "single", "double", "hold"]),
        e::battery(),
        e::temperature(),
    ],

    from_zigbee: [fz::command_status_change_notification_action(), fz::battery(), fz::temperature()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
