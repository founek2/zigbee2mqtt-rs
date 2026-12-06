// Shelly SBMO-103Z — BLU Motion ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

// shellyModernExtend.shellyLightLevel(): coarse light level on Shelly's custom cluster 0xFC21
fn shelly_light_level() {
    [
        custom_cluster("shellyLightLevel", 0xfc21, #{
            lightLevel: #{ id: 0x0000, type: "uint8", manufacturer_code: 0x1490 },
            darkThreshold: #{ id: 0x0001, type: "uint24", manufacturer_code: 0x1490 },
            brightThreshold: #{ id: 0x0002, type: "uint24", manufacturer_code: 0x1490 },
        }, #{ manufacturer_code: 5264 }),
        enum_lookup(#{
            name: "light_level",
            cluster: "shellyLightLevel",
            attribute: "lightLevel",
            lookup: [["dark", 0], ["twilight", 1], ["bright", 2]],
            description: "Coarse light level",
            reporting: #{ min: "1_MINUTE", max: 900, change: 0 },
            access: "STATE_GET",
        }),
        numeric(#{
            name: "dark_threshold",
            cluster: "shellyLightLevel",
            attribute: "darkThreshold",
            value_min: 0,
            value_max: 65535,
            description: "Lux threshold below which light level is dark",
            unit: "lx",
            access: "ALL",
        }),
        numeric(#{
            name: "bright_threshold",
            cluster: "shellyLightLevel",
            attribute: "brightThreshold",
            value_min: 0,
            value_max: 65535,
            description: "Lux threshold above which light level is bright",
            unit: "lx",
            access: "ALL",
        }),
    ]
}

device(#{
    fingerprint: [#{ model_id: "BLU Motion ZB", manufacturer_name: "Shelly" }],
    model: "SBMO-103Z",
    vendor: "Shelly",
    description: "BLU Motion ZB",
    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
    ] + shelly_light_level() + [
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
