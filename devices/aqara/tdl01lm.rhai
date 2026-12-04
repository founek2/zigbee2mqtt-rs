// Aqara TDL01LM — Spotlight T3
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn128").

device(#{
    zigbee_model: ["lumi.light.acn128"],
    model: "TDL01LM",
    vendor: "Aqara",
    description: "Spotlight T3",
    white_label: [
        #{ vendor: "Aqara", model: "MZSD11LM" },
        #{ vendor: "Aqara", model: "MZSD12LM" },
        #{ vendor: "Aqara", model: "MZTD11LM" },
    ],
    ota: true,

    extend: [
        lumi::light(#{ color: false, color_temp: true, color_temp_range: [166, 370], level_config: #{ features: ["on_transition_time", "off_transition_time", "on_level"] }, power_outage_memory: "enum" }),
        numeric(#{ name: "min_brightness", value_min: 0, value_max: 99, unit: "%", cluster: "manuSpecificLumi",
                   attribute: #{ id: 0x0515, type: 0x20 }, description: "Minimum brightness level",
                   manufacturer_code: lumi::MANUFACTURER_CODE }),
        numeric(#{ name: "max_brightness", value_min: 1, value_max: 100, unit: "%", cluster: "manuSpecificLumi",
                   attribute: #{ id: 0x0516, type: 0x20 }, description: "Maximum brightness level",
                   manufacturer_code: lumi::MANUFACTURER_CODE }),
        lumi::zigbee_ota(),
    ],
});
