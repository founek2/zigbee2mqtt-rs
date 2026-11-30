// ADEO 83633205 — Smart 4 in 1 sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "83633205").

device(#{
    zigbee_model: ["ZB-SMART-PIRTH-V3"],
    model: "83633205",
    vendor: "ADEO",
    description: "Smart 4 in 1 sensor",

    extend: [
        battery(),
        illuminance(),
        temperature(),
        humidity(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
