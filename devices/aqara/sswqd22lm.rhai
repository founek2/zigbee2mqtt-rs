// Aqara SSWQD22LM — Spotlight T2 Pro
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn040").

device(#{
    zigbee_model: ["lumi.light.acn040"],
    model: "SSWQD22LM",
    vendor: "Aqara",
    description: "Spotlight T2 Pro",
    white_label: [
        #{ vendor: "Aqara", model: "ZNSD07LM" },
        #{ vendor: "Aqara", model: "ZNSD08LM" },
        #{ vendor: "Aqara", model: "ZNSD09LM" },
        #{ vendor: "Aqara", model: "ZNSD10LM" },
    ],
    ota: true,

    extend: [
        lumi::light(#{ color: false, color_temp: true, color_temp_range: [166, 370], level_config: #{ features: ["on_transition_time", "off_transition_time", "on_level"] } }),
        numeric(#{ name: "min_brightness", value_min: 0, value_max: 99, unit: "%", cluster: "manuSpecificLumi",
                   attribute: #{ id: 0x0515, type: 0x20 }, description: "Minimum brightness level",
                   manufacturer_code: lumi::MANUFACTURER_CODE }),
        numeric(#{ name: "max_brightness", value_min: 1, value_max: 100, unit: "%", cluster: "manuSpecificLumi",
                   attribute: #{ id: 0x0516, type: 0x20 }, description: "Maximum brightness level",
                   manufacturer_code: lumi::MANUFACTURER_CODE }),
        lumi::zigbee_ota(),
    ],
});
