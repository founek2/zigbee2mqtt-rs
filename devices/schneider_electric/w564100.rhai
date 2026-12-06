// Schneider Electric W564100 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "W564100").

device(#{
    zigbee_model: ["W564100"],
    model: "W564100",
    vendor: "Schneider Electric",
    description: "Motion sensor",

    extend: [
        on_off(#{ power_on_behavior: false }),
        illuminance(#{ scale: "raw" }),
        temperature(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_2"] }),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
