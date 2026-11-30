// OWON DWS312 — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "DWS312").

device(#{
    zigbee_model: ["DWS312", "DWS332-E"],
    model: "DWS312",
    vendor: "OWON",
    description: "Door/window sensor",
    white_label: [
        #{ vendor: "OWON", model: "DWS332-E", description: "Door/window sensor" },
    ],

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low", "tamper"] }),
    ],
});
