// Schneider Electric CCT595011 — Wiser motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT595011").

device(#{
    zigbee_model: ["CCT595011_AS"],
    model: "CCT595011",
    vendor: "Schneider Electric",
    description: "Wiser motion sensor",
    version: "0.0.1",
    ota: true,

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_2", "battery_low"] }),
        illuminance(),
        enum_lookup(#{ name: "sensitivity_level", description: "Sensitivity level for the occupancy sensor", attribute: "currentZoneSensitivityLevel", cluster: "ssIasZone", lookup: [["low", 0], ["medium", 1], ["high", 2]], entity_category: "config" }),
    ],
});
