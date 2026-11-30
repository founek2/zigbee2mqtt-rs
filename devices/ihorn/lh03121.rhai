// iHORN LH03121 — Door contact DNAKE SH-DM-S01
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "LH03121").

device(#{
    zigbee_model: ["LH03121"],
    model: "LH03121",
    vendor: "iHORN",
    description: "Door contact DNAKE SH-DM-S01",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low", "tamper"] }),
        battery(),
    ],
});
