// Sercomm XHS2-SE — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "XHS2-SE").

device(#{
    zigbee_model: ["XHS2-SE"],
    model: "XHS2-SE",
    vendor: "Sercomm",
    description: "Magnetic door & window contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    extend: [
        poll_control(#{ long_poll_interval: 24, checkin_interval: 13200 }),
        extend(#{
            options: [e::numeric("battery_poll_interval", access::SET).with_description("Interval in seconds between battery reads, -1 to disable (default 43200)").with_value_min(-1)],
            poll: #{ interval: 43200, option: "battery_poll_interval", actions: [
                zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
            ] },
        }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
