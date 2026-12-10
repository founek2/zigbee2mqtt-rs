// Lorenz Brun FanBee — Fan with valve
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "FanBee").

device(#{
    zigbee_model: ["FanBee1", "Fanbox2"],
    model: "FanBee",
    vendor: "Lorenz Brun",
    description: "Fan with valve",

    exposes: [
        e::fan().with_state().with_speed(),
    ],

    from_zigbee: [fz::on_off(), fz::fan_speed()],
    to_zigbee: [tz::on_off(), tz::fan_speed()],
});
