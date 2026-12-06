// Shelly S4SN-0U61X — Presence Gen4 Zigbee
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Occupancy is reported per tracked person on endpoints 1-10 (native, with reporting set up on
// every endpoint). The zone delays, sensor settings and eco mode are written over RPC (native
// `rpc_setup` features); the firmware cannot report them back, and zone discovery
// (`PresenceZonesAuto`) needs RPC reads it can't answer, so a single zone is assumed unless
// `meta.presence_zone_count` says otherwise.

device(#{
    fingerprint: [#{ model_id: "Presence", manufacturer_name: "Shelly" }],
    model: "S4SN-0U61X",
    vendor: "Shelly",
    description: "Presence Gen4 Zigbee",
    extend: [
        device_endpoints(#{ endpoints: #{ "1": 1, "2": 2, "3": 3, "4": 4, "5": 5, "6": 6, "7": 7, "8": 8, "9": 9, "10": 10 } }),
        shelly::presence_occupancy(),
        // shellyLightLevel()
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
            reporting: false,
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
            reporting: false,
            description: "Lux threshold above which light level is bright",
            unit: "lx",
            access: "ALL",
        }),
        identify(),
        shelly::custom_clusters(),
        shelly::rpc_setup(["PresenceZonesAuto", "PresenceZoneConfig", "PresenceSensorConfig", "EcoMode"]),
        shelly::wifi_setup(),
    ],
});
