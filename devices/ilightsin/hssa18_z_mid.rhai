// iLightsIn HSSA18-Z-MID — Zhaga module
// Port of the zigbee-herdsman-converters definition (src/devices/ilightsin.ts, "HSSA18-Z-MID").

device(#{
    zigbee_model: ["13D"],
    model: "HSSA18-Z-MID",
    vendor: "iLightsIn",
    description: "Zhaga module",

    extend: [
        light(),
        illuminance(),
        occupancy(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
