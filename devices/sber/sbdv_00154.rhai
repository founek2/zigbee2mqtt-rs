// Sber SBDV-00154 — Smart water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00154").

device(#{
    fingerprint: [
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_c8bqthpo" },
    ],
    model: "SBDV-00154",
    vendor: "Sber",
    description: "Smart water leak sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
    ],
});
