// Lidl HG06335/HG07310 — Silvercrest smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06335/HG07310").

device(#{
    fingerprint: [
        #{ model_id: "TY0202", manufacturer_name: "_TZ1800_fcdjzz3s" },
    ],
    model: "HG06335/HG07310",
    vendor: "Lidl",
    description: "Silvercrest smart motion sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_status_reporting: true, zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
