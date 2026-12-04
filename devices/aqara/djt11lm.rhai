// Aqara DJT11LM — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.vibration.aq1").

fn angle_axis(name) {
    e::numeric(name, access::STATE).with_value_min(-90).with_value_max(90).with_unit("°")
}

fn axis(name, label) {
    e::numeric(name, access::STATE).with_description(`Accelerometer ${label} value`)
}

device(#{
    zigbee_model: ["lumi.vibration.aq1"],
    model: "DJT11LM",
    vendor: "Aqara",
    description: "Vibration sensor",

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::vibration_analog(),
    ],
    to_zigbee: [lumi::tz_vibration_sensitivity()],
    exposes: [
        e::battery(),
        e::device_temperature(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::action(["vibration", "tilt", "drop"]),
        e::numeric("strength", access::STATE),
        e::numeric("sensitivity", access::STATE_SET).with_description("Sensitivity, 1 = highest, 21 = lowest").with_value_min(1).with_value_max(21),
        angle_axis("angle_x"),
        angle_axis("angle_y"),
        angle_axis("angle_z"),
        axis("x_axis", "X"),
        axis("y_axis", "Y"),
        axis("z_axis", "Z"),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    extend: [quirk_checkin_interval("1_HOUR")],
});
