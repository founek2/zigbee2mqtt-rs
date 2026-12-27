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
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
