// Sber SBDV-00030 — Smart opening sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00030").

device(#{
    fingerprint: [
        #{ model_id: "TS0203", manufacturer_name: "_TYZB01_epni2jgy" },
    ],
    model: "SBDV-00030",
    vendor: "Sber",
    description: "Smart opening sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
