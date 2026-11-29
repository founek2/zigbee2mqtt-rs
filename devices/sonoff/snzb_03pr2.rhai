// SONOFF SNZB-03PR2 — Zigbee PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-03PR2"],
    model: "SNZB-03PR2",
    vendor: "SONOFF",
    description: "Zigbee PIR sensor",
    ota: true,
    extend: [
        custom_cluster("customClusterEwelink", 0xfc11, #{ illuminationCompensationOffset: #{ id: 0x2018, type: "int16" } }),
        occupancy(#{ reporting: false }),
        illuminance(#{ reporting: false }),
        battery(#{ percentage: true, voltage: false }),
        numeric(#{
            name: "pir_occupied_to_unoccupied_delay",
            cluster: "msOccupancySensing",
            attribute: #{ id: 0x0010, type: "uint16" },
            description: "Detection Duration",
            value_min: 5,
            value_max: 60,
            unit: "s",
            access: "ALL",
            entity_category: "config",
            label: "Detection Duration",
        }),
        // fzConvert of the numeric above: the device is not fully spec compliant and may report
        // the value under raw attribute keys
        extend(#{ from_zigbee: [#{
            cluster: "msOccupancySensing",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                for key in ["pirOToUDelay", "16", "15360"] {
                    let v = msg.data[key];
                    if type_of(v) == "i64" || type_of(v) == "f64" {
                        return #{ pir_occupied_to_unoccupied_delay: v };
                    }
                }
                ()
            },
        }] }),
        numeric(#{
            name: "illumination_compensation_offset",
            cluster: "customClusterEwelink",
            attribute: "illuminationCompensationOffset",
            description: "Light intensity calibration offset",
            label: "Illumination calibration",
            value_min: -1000,
            value_max: 1000,
            unit: "lx",
            entity_category: "config",
            access: "ALL",
        }),
    ],
});
