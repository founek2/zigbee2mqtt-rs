// Candeo C-ZB-SEWA — Water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SEWA").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SEWA", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SEWA",
    vendor: "Candeo",
    description: "Water sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"] }),
    ],
});
