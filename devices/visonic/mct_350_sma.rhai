// Visonic MCT-350 SMA — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "MCT-350 SMA").

device(#{
    zigbee_model: ["MCT-350 SMA"],
    model: "MCT-350 SMA",
    vendor: "Visonic",
    description: "Magnetic door & window contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature()],

    extend: [
        poll_control(#{ long_poll_interval: 1200 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
