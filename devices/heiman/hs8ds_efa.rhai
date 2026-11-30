// Heiman HS8DS-EFA — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS8DS-EFA").

device(#{
    zigbee_model: ["HS8DS-EF2-3.0"],
    model: "HS8DS-EFA",
    vendor: "Heiman",
    description: "Door sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
