// Heiman HS15A-M — Smart smoke alarm relabeled for zipato
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS15A-M").

device(#{
    zigbee_model: ["HS15A-M"],
    model: "HS15A-M",
    vendor: "Heiman",
    description: "Smart smoke alarm relabeled for zipato",

    extend: [
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
        ias_warning(),
    ],
});
