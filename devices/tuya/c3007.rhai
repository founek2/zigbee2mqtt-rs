// Tuya C3007 — Pressure pad sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "C3007").

device(#{
    fingerprint: [
        #{ model_id: "TS0203", manufacturer_name: "_TZ3000_pjb1ua0m" },
    ],
    model: "C3007",
    vendor: "Tuya",
    description: "Pressure pad sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "pressure", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(#{ voltage: true }),
    ],
});
