// Quirky POFLW-WH02 — Smart water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/quirky.ts, "POFLW-WH02").

device(#{
    zigbee_model: ["Overflow"],
    model: "POFLW-WH02",
    vendor: "Quirky",
    description: "Smart water leak sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
