// OWON PIR313-P — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PIR313-P").

device(#{
    zigbee_model: ["PIR313-P"],
    model: "PIR313-P",
    vendor: "OWON",
    description: "Motion sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low", "tamper"] }),
    ],
});
