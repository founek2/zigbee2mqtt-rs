// Shelly SBMO-103Z — BLU Motion ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

import "local";

device(#{
    fingerprint: [#{ model_id: "BLU Motion ZB", manufacturer_name: "Shelly" }],
    model: "SBMO-103Z",
    vendor: "Shelly",
    description: "BLU Motion ZB",
    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
    ] + local::shelly_light_level() + [
        enum_lookup(#{
            name: "motion_sensitivity",
            cluster: "ssIasZone",
            attribute: "currentZoneSensitivityLevel",
            lookup: [["low", 1], ["medium", 2], ["high", 3]],
            description: "Motion sensor sensitivity",
            access: "ALL",
            entity_category: "config",
        }),
        identify(),
    ],
    configure: [zcl::read("ssIasZone", ["currentZoneSensitivityLevel"])],
});
