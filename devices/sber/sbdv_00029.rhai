// Sber SBDV-00029 — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00029").

device(#{
    fingerprint: [
        #{ model_id: "SM0202", manufacturer_name: "_TYZB01_2jzbhomb" },
    ],
    model: "SBDV-00029",
    vendor: "Sber",
    description: "Smart motion sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"], alarm_timeout: true }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
