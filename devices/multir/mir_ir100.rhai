// MultIR MIR-IR100 — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-IR100").

device(#{
    zigbee_model: ["MIR-IL100", "MIR-IR100", "MIR-IR100-E"],
    model: "MIR-IR100",
    vendor: "MultIR",
    description: "PIR sensor",
    white_label: [
        #{ vendor: "Intelbras", model: "MSM 1001", fingerprint: [#{ model_id: "MIR-IR100-E" }] },
    ],

    extend: [
        battery(),
        illuminance(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        enum_lookup(#{ name: "sensitivity", cluster: "ssIasZone", attribute: "currentZoneSensitivityLevel", description: "Sensitivity of the pir detector", lookup: [["low", 0], ["medium", 1], ["high", 2]], entity_category: "config" }),
    ],
});
