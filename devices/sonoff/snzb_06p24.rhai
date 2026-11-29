// SONOFF SNZB-06P24 — Zigbee occupancy sensor with illuminance
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-06P24"],
    model: "SNZB-06P24",
    vendor: "SONOFF",
    description: "Zigbee occupancy sensor with illuminance",
    ota: true,
    extend: [
        custom_cluster("customClusterEwelink", 0xfc11, #{
            occupancyZoneEnable: #{ id: 0x2016, type: "bitmap16" },
            illuminationCompensationOffset: #{ id: 0x2018, type: "int16" },
            radarSensitivitySetting: #{ id: 0x2021, type: "int8" },
        }),
        // official cluster
        illuminance(#{ reporting: false }),
        occupancy(#{ reporting: false }),
        numeric(#{
            name: "pir_o_to_u_delay",
            label: "Occupancy timeout",
            cluster: "msOccupancySensing",
            attribute: "pirOToUDelay",
            description: "Occupied to Unoccupied Delay (30 s+ recommended to reduce missed detection.)",
            value_min: 15,
            value_max: 65535,
            unit: "s",
            entity_category: "config",
        }),
        // private cluster
        sonoff::occupancy_zone_enable(8, 0.5, true),
        numeric(#{
            name: "illuminance_calibration",
            cluster: "customClusterEwelink",
            attribute: "illuminationCompensationOffset",
            description: "Illuminance compensation offset",
            value_min: -1000,
            value_max: 1000,
            unit: "lx",
            entity_category: "config",
        }),
        numeric(#{
            name: "radar_sensitivity",
            cluster: "customClusterEwelink",
            attribute: "radarSensitivitySetting",
            description: "Radar sensitivity level",
            value_min: -6,
            value_max: 6,
            value_step: 1,
            entity_category: "config",
            label: "Fine-tune Sensitivity",
        }),
        sonoff::spatial_learning(),
    ],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::read("msOccupancySensing", ["pirOToUDelay"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("customClusterEwelink", ["occupancyZoneEnable"], #{ endpoint: 1 })),
    ],
});
