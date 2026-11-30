// Besisglas WL01 — Zigbee water leak sensor with wired probe
// Port of the zigbee-herdsman-converters definition (src/devices/besisglas.ts, "WL01").

device(#{
    fingerprint: [
        #{ model_id: "SNZB-05P", manufacturer_name: "Zbeacon" },
    ],
    model: "WL01",
    vendor: "Besisglas",
    description: "Zigbee water leak sensor with wired probe",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        force_power_source("Battery"),
    ],
});
