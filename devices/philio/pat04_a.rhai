// Philio PAT04-A — Water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/philio.ts, "PAT04-A").

device(#{
    zigbee_model: ["PAT04A-v1.1.5"],
    model: "PAT04-A",
    vendor: "Philio",
    description: "Water leak detector",
    white_label: [
        #{ vendor: "Evology", model: "PAT04-A" },
    ],

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
